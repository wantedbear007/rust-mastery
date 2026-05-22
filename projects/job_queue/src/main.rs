mod job;
mod queue;
mod worker;

use job::{Job, JobType, Priority};
use queue::JobQueue;
use std::sync::Arc;
use tracing_subscriber::EnvFilter;
use worker::Worker;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let queue = Arc::new(JobQueue::new());
    let (result_tx, mut result_rx) = tokio::sync::mpsc::unbounded_channel();

    for i in 0..4 {
        let queue = queue.clone();
        let result_tx = result_tx.clone();
        let worker = Worker::new(i);
        tokio::spawn(async move {
            worker.run(queue, result_tx).await;
        });
    }
    drop(result_tx);

    let jobs = vec![
        Job::new(
            JobType::SendEmail {
                to: "user@example.com".into(),
                subject: "Welcome!".into(),
                body: "Thanks for joining".into(),
            },
            Priority::High,
        ),
        Job::new(
            JobType::ProcessData {
                source: "s3://bucket/data.csv".into(),
                query: "SELECT * FROM records".into(),
            },
            Priority::Normal,
        ),
        Job::new(
            JobType::GenerateReport {
                report_name: "monthly_summary".into(),
                format: "pdf".into(),
            },
            Priority::Low,
        ),
        Job::new(
            JobType::SendEmail {
                to: "admin@example.com".into(),
                subject: "Alert".into(),
                body: "Server load high".into(),
            },
            Priority::Critical,
        ),
    ];

    for job in jobs {
        queue.enqueue(job).await;
    }

    let mut completed = 0u32;
    let mut failed = 0u32;
    while let Some(result) = result_rx.recv().await {
        match result.status {
            job::JobStatus::Completed => {
                completed += 1;
                tracing::info!("Job {} completed", result.id);
            }
            job::JobStatus::Failed => {
                failed += 1;
                tracing::error!("Job {} failed", result.id);
            }
            _ => {}
        }
        if completed + failed >= 4 {
            break;
        }
    }

    queue.shutdown().await;
    tracing::info!(
        "All jobs processed. Completed: {}, Failed: {}",
        completed,
        failed
    );
}
