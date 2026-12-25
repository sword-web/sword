use std::any::TypeId;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use sword::jobs::{JobScheduler, Uuid, repeated};
use sword::prelude::*;

use crate::support::{Probe, poll_until};

#[controller(kind = Controller::Jobs)]
struct RunJob {
    probe: Arc<Probe>,
}

impl RunJob {
    #[repeated(Duration::from_millis(50))]
    async fn tick(&self, _: Uuid, _: JobScheduler) {
        self.probe.inc();
    }
}

#[controller(kind = Controller::Jobs)]
struct ShutdownJob {
    probe: Arc<Probe>,
}

impl ShutdownJob {
    #[repeated(Duration::from_secs(1))]
    async fn tick(&self, _: Uuid, _: JobScheduler) {
        self.probe.inc();
    }
}

#[tokio::test]
async fn run_returns_when_shutdown_is_cancelled() {
    let probe = Probe::new();
    let state = State::new();
    state.insert(probe.clone());

    let runtime = sword::internal::jobs::JobSchedulerRuntime::new(
        state,
        HashSet::from([TypeId::of::<RunJob>()]),
    );
    let shutdown = sword::internal::core::Shutdown::new();

    let task = tokio::spawn(runtime.run(shutdown.clone()));

    poll_until(
        || probe.count() >= 1,
        Duration::from_secs(2),
        "job started by run to execute",
    )
    .await;

    shutdown.cancel();

    let result = tokio::time::timeout(Duration::from_secs(2), task)
        .await
        .expect("run should finish after shutdown")
        .expect("run task should not panic");
    assert!(result.is_ok(), "run returned an error: {result:?}");
}

#[tokio::test]
async fn shutdown_stops_future_ticks() {
    let probe = Probe::new();
    let state = State::new();
    state.insert(probe.clone());

    let runtime = sword::internal::jobs::JobSchedulerRuntime::new(
        state,
        HashSet::from([TypeId::of::<ShutdownJob>()]),
    );

    let mut scheduler = runtime.start().await.expect("scheduler should start");

    poll_until(
        || probe.count() >= 1,
        Duration::from_secs(2),
        "job to run before shutdown",
    )
    .await;

    scheduler.shutdown().await.unwrap();
    let count_at_shutdown = probe.count();

    tokio::time::sleep(Duration::from_millis(2200)).await;
    assert_eq!(
        probe.count(),
        count_at_shutdown,
        "the scheduler kept running jobs after shutdown"
    );
}
