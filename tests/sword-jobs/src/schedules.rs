use std::any::TypeId;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use sword::jobs::{JobScheduler, Uuid, cron, once, repeated};
use sword::prelude::*;

use crate::support::{Probe, poll_until};

#[controller(kind = Controller::Jobs)]
struct OnceJob {
    probe: Arc<Probe>,
}

impl OnceJob {
    #[once(Duration::from_millis(50))]
    async fn run_once(&self, _: Uuid, _: JobScheduler) {
        self.probe.inc();
    }
}

#[controller(kind = Controller::Jobs)]
struct CronJob {
    probe: Arc<Probe>,
}

impl CronJob {
    #[cron("* * * * * *")]
    async fn every_second(&self, _: Uuid, _: JobScheduler) {
        self.probe.inc();
    }
}

#[controller(kind = Controller::Jobs)]
struct TwoJobs {
    probe: Arc<Probe>,
}

impl TwoJobs {
    #[repeated(Duration::from_millis(50))]
    async fn repeated_job(&self, _: Uuid, _: JobScheduler) {
        self.probe.inc();
    }

    #[once(Duration::from_millis(50))]
    async fn one_shot_job(&self, _: Uuid, _: JobScheduler) {
        self.probe.inc_second();
    }
}

#[tokio::test]
async fn once_job_runs_once_and_does_not_repeat() {
    let probe = Probe::new();
    let state = State::new();
    state.insert(probe.clone());

    let runtime = sword::internal::jobs::JobSchedulerRuntime::new(
        state,
        HashSet::from([TypeId::of::<OnceJob>()]),
    );

    let mut scheduler = runtime.start().await.expect("scheduler should start");

    poll_until(
        || probe.count() >= 1,
        Duration::from_secs(2),
        "once job to run",
    )
    .await;

    tokio::time::sleep(Duration::from_millis(900)).await;
    assert_eq!(probe.count(), 1, "a one-shot job must not run again");

    scheduler.shutdown().await.unwrap();
}

#[tokio::test]
async fn cron_job_runs_repeatedly_on_schedule() {
    let probe = Probe::new();
    let state = State::new();
    state.insert(probe.clone());

    let runtime = sword::internal::jobs::JobSchedulerRuntime::new(
        state,
        HashSet::from([TypeId::of::<CronJob>()]),
    );

    let mut scheduler = runtime.start().await.expect("scheduler should start");

    poll_until(
        || probe.count() >= 2,
        Duration::from_secs(4),
        "cron job to run twice",
    )
    .await;

    assert!(
        probe.count() >= 2,
        "a per-second cron job should run more than once"
    );

    scheduler.shutdown().await.unwrap();
}

#[tokio::test]
async fn two_jobs_in_same_controller_run_independently() {
    let probe = Probe::new();
    let state = State::new();
    state.insert(probe.clone());

    let runtime = sword::internal::jobs::JobSchedulerRuntime::new(
        state,
        HashSet::from([TypeId::of::<TwoJobs>()]),
    );

    let mut scheduler = runtime.start().await.expect("scheduler should start");

    poll_until(
        || probe.count() >= 1 && probe.second_count() >= 1,
        Duration::from_secs(2),
        "both jobs of the controller to run",
    )
    .await;

    assert!(probe.count() >= 1, "repeated job did not run");
    assert!(probe.second_count() >= 1, "one-shot job did not run");

    scheduler.shutdown().await.unwrap();
}
