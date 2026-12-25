#[cfg(test)]
mod lifecycle;
#[cfg(test)]
mod registration;
#[cfg(test)]
mod schedules;
#[cfg(test)]
mod support;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use sword::jobs::{JobScheduler, Uuid, repeated};
use sword::prelude::*;

#[cfg(test)]
use crate::support::poll_until;

static RUNS: AtomicUsize = AtomicUsize::new(0);

#[controller(kind = Controller::Jobs)]
pub struct TestJob {}

impl TestJob {
    #[repeated(Duration::from_secs(1))]
    async fn tick(&self, _: Uuid, _: JobScheduler) {
        RUNS.fetch_add(1, Ordering::SeqCst);
    }
}

#[tokio::test]
async fn repeated_job_runs() {
    let state = sword::internal::core::State::new();
    let registry = ControllerRegistry::new();
    registry.register::<TestJob>();

    let runtime = sword::internal::jobs::JobSchedulerRuntime::new(
        state,
        registry.get_by_kind(Controller::Jobs),
    );

    let mut scheduler = runtime.start().await.expect("job scheduler should start");

    poll_until(
        || RUNS.load(Ordering::SeqCst) >= 2,
        Duration::from_secs(4),
        "repeated job to run twice",
    )
    .await;

    assert!(RUNS.load(Ordering::SeqCst) >= 2, "job did not repeat");

    scheduler.shutdown().await.unwrap();
}
