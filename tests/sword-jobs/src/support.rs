use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

#[derive(Clone, Default)]
pub(crate) struct Probe {
    first: Arc<AtomicUsize>,
    second: Arc<AtomicUsize>,
}

impl Probe {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn inc(&self) {
        self.first.fetch_add(1, Ordering::SeqCst);
    }

    pub(crate) fn inc_second(&self) {
        self.second.fetch_add(1, Ordering::SeqCst);
    }

    pub(crate) fn count(&self) -> usize {
        self.first.load(Ordering::SeqCst)
    }

    pub(crate) fn second_count(&self) -> usize {
        self.second.load(Ordering::SeqCst)
    }
}

pub(crate) async fn poll_until<F>(mut predicate: F, timeout: Duration, label: &str)
where
    F: FnMut() -> bool,
{
    let started = Instant::now();

    while !predicate() {
        if started.elapsed() >= timeout {
            panic!("timed out waiting for {label}");
        }

        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}
