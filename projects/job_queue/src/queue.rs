use crate::job::Job;
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::sync::Arc;
use tokio::sync::{Mutex, Notify};

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct PriorityJob(pub Job);

impl Ord for PriorityJob {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0
            .priority
            .cmp(&other.0.priority)
            .then_with(|| other.0.created_at.cmp(&self.0.created_at))
    }
}

impl PartialOrd for PriorityJob {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub struct JobQueue {
    pending: Arc<Mutex<BinaryHeap<PriorityJob>>>,
    notify: Arc<Notify>,
    shutdown: Arc<Mutex<bool>>,
}

impl JobQueue {
    pub fn new() -> Self {
        JobQueue {
            pending: Arc::new(Mutex::new(BinaryHeap::new())),
            notify: Arc::new(Notify::new()),
            shutdown: Arc::new(Mutex::new(false)),
        }
    }

    pub async fn enqueue(&self, job: Job) {
        let mut pending = self.pending.lock().await;
        pending.push(PriorityJob(job));
        self.notify.notify_one();
    }

    pub async fn dequeue(&self) -> Option<Job> {
        loop {
            if *self.shutdown.lock().await {
                return None;
            }
            let mut pending = self.pending.lock().await;
            if let Some(job) = pending.pop() {
                return Some(job.0);
            }
            drop(pending);
            self.notify.notified().await;
        }
    }

    pub async fn shutdown(&self) {
        *self.shutdown.lock().await = true;
        self.notify.notify_waiters();
    }

    pub async fn len(&self) -> usize {
        self.pending.lock().await.len()
    }

    pub async fn is_empty(&self) -> bool {
        self.pending.lock().await.is_empty()
    }
}
