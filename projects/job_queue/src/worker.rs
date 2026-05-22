use crate::job::{Job, JobStatus, JobType};
use crate::queue::JobQueue;
use chrono::Utc;
use rand::Rng;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use tracing::{error, info};

pub struct Worker {
    pub id: usize,
}

impl Worker {
    pub fn new(id: usize) -> Self {
        Worker { id }
    }

    pub async fn run(self, queue: Arc<JobQueue>, results: mpsc::UnboundedSender<Job>) {
        loop {
            let mut job = match queue.dequeue().await {
                Some(j) => j,
                None => break,
            };

            job.status = JobStatus::Running;
            job.updated_at = Utc::now();
            info!(
                "Worker {} processing job {} ({:?})",
                self.id, job.id, job.job_type
            );

            let success = Self::execute(&job).await;

            if success {
                job.status = JobStatus::Completed;
                job.updated_at = Utc::now();
                info!("Worker {} completed job {}", self.id, job.id);
                let _ = results.send(job);
            } else {
                job.retry_count += 1;
                if job.retry_count <= job.max_retries {
                    job.status = JobStatus::Retrying;
                    job.updated_at = Utc::now();
                    info!(
                        "Worker {} retrying job {} (attempt {}/{})",
                        self.id, job.id, job.retry_count, job.max_retries
                    );
                    let backoff = Duration::from_secs(2u64.pow(job.retry_count));
                    tokio::time::sleep(backoff).await;
                    queue.enqueue(job).await;
                } else {
                    job.status = JobStatus::Failed;
                    job.updated_at = Utc::now();
                    error!(
                        "Worker {} job {} failed after {} retries",
                        self.id, job.id, job.max_retries
                    );
                    let _ = results.send(job);
                }
            }
        }
    }

    async fn execute(job: &Job) -> bool {
        match &job.job_type {
            JobType::SendEmail { to, subject, .. } => {
                info!("Sending email to {}: {}", to, subject);
                tokio::time::sleep(Duration::from_millis(100)).await;
                rand::thread_rng().gen_bool(0.8)
            }
            JobType::ProcessData { source, .. } => {
                info!("Processing data from {}", source);
                tokio::time::sleep(Duration::from_millis(200)).await;
                rand::thread_rng().gen_bool(0.7)
            }
            JobType::GenerateReport { report_name, .. } => {
                info!("Generating report: {}", report_name);
                tokio::time::sleep(Duration::from_millis(150)).await;
                rand::thread_rng().gen_bool(0.9)
            }
        }
    }
}
