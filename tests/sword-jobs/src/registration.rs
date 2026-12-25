use std::any::TypeId;
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use sword::jobs::{JobScheduler, Uuid, cron, repeated};
use sword::prelude::*;

use crate::support::{Probe, poll_until};

static UNREGISTERED_HITS: AtomicUsize = AtomicUsize::new(0);

#[controller(kind = Controller::Jobs)]
struct RegisteredJob {
    probe: Arc<Probe>,
}

impl RegisteredJob {
    #[repeated(Duration::from_millis(50))]
    async fn tick(&self, _: Uuid, _: JobScheduler) {
        self.probe.inc();
    }
}

#[controller(kind = Controller::Jobs)]
struct UnregisteredJob;

impl UnregisteredJob {
    #[repeated(Duration::from_millis(50))]
    async fn tick(&self, _: Uuid, _: JobScheduler) {
        UNREGISTERED_HITS.fetch_add(1, Ordering::SeqCst);
    }
}

#[controller(kind = Controller::Jobs)]
struct DiJob {
    probe: Arc<Probe>,
}

impl DiJob {
    #[repeated(Duration::from_millis(50))]
    async fn tick(&self, _: Uuid, _: JobScheduler) {
        self.probe.inc();
    }
}

struct MissingDependency;

#[controller(kind = Controller::Jobs)]
struct MissingDepJob {
    dep: Arc<MissingDependency>,
}

impl MissingDepJob {
    #[repeated(Duration::from_millis(50))]
    async fn tick(&self, _: Uuid, _: JobScheduler) {
        let _ = &self.dep;
    }
}

#[controller(kind = Controller::Jobs)]
struct InvalidCronJob;

impl InvalidCronJob {
    #[cron("not a cron")]
    async fn broken(&self, _: Uuid, _: JobScheduler) {}
}

#[tokio::test]
async fn only_registered_controller_jobs_run() {
    let probe = Probe::new();
    let state = State::new();
    state.insert(probe.clone());

    let runtime = sword::internal::jobs::JobSchedulerRuntime::new(
        state,
        HashSet::from([TypeId::of::<RegisteredJob>()]),
    );

    let mut scheduler = runtime.start().await.expect("scheduler should start");

    poll_until(
        || probe.count() >= 1,
        Duration::from_secs(2),
        "registered controller job to run",
    )
    .await;

    tokio::time::sleep(Duration::from_millis(700)).await;
    assert_eq!(
        UNREGISTERED_HITS.load(Ordering::SeqCst),
        0,
        "a controller not passed to the runtime must not run"
    );

    scheduler.shutdown().await.unwrap();
}

#[tokio::test]
async fn empty_controller_set_starts_and_shuts_down_cleanly() {
    let runtime = sword::internal::jobs::JobSchedulerRuntime::new(State::new(), HashSet::new());

    let mut scheduler = runtime.start().await.expect("empty scheduler should start");
    scheduler
        .shutdown()
        .await
        .expect("empty scheduler should shut down");
}

#[tokio::test]
async fn job_controller_receives_injected_provider() {
    let probe = Probe::new();
    let state = State::new();
    state.insert(probe.clone());

    let runtime = sword::internal::jobs::JobSchedulerRuntime::new(
        state,
        HashSet::from([TypeId::of::<DiJob>()]),
    );

    let mut scheduler = runtime.start().await.expect("scheduler should start");

    poll_until(
        || probe.count() >= 1,
        Duration::from_secs(2),
        "job using the injected provider to run",
    )
    .await;

    assert!(
        probe.count() >= 1,
        "the controller should have received the injected provider"
    );

    scheduler.shutdown().await.unwrap();
}

#[tokio::test]
async fn missing_controller_dependency_fails_start() {
    let runtime = sword::internal::jobs::JobSchedulerRuntime::new(
        State::new(),
        HashSet::from([TypeId::of::<MissingDepJob>()]),
    );

    let error = match runtime.start().await {
        Ok(_) => panic!("missing dependency should fail the start"),
        Err(error) => error,
    };
    assert_eq!(
        error.diagnostic().code().to_string(),
        "sword.build.jobs",
        "unexpected diagnostic code"
    );
}

#[tokio::test]
async fn invalid_cron_expression_fails_start() {
    let runtime = sword::internal::jobs::JobSchedulerRuntime::new(
        State::new(),
        HashSet::from([TypeId::of::<InvalidCronJob>()]),
    );

    let error = match runtime.start().await {
        Ok(_) => panic!("invalid cron expression should fail the start"),
        Err(error) => error,
    };
    assert_eq!(
        error.diagnostic().code().to_string(),
        "sword.build.jobs",
        "unexpected diagnostic code"
    );
}
