use chrono::{DateTime, Utc};
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};
use uuid::Uuid;

#[derive(Debug, Clone)]
enum JobStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

#[derive(Debug, Clone)]
struct Job {
    id: String,
    job_type: String,
    payload: String,
    status: JobStatus,
    retries: u32,
    max_retries: u32,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl Job {
    fn new(job_type: String, payload: String) -> Self {
        Job {
            id: Uuid::new_v4().to_string(),
            job_type,
            payload,
            status: JobStatus::Pending,
            retries: 0,
            max_retries: 3,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }
}

struct JobWithSender {
    job: Job,
    result_tx: tokio::sync::oneshot::Sender<Job>,
}

async fn worker(
    id: usize,
    job_rx: Arc<Mutex<mpsc::Receiver<JobWithSender>>>,
    shutdown_rx: tokio::sync::watch::Receiver<bool>,
) {
    tracing::info!("Worker {} started", id);

    loop {
        if *shutdown_rx.borrow() {
            tracing::info!("Worker {} shutting down", id);
            break;
        }

        let job_item = {
            let mut rx = job_rx.lock().await;
            rx.recv().await
        };

        let job_item = match job_item {
            Some(j) => j,
            None => break,
        };

        let mut job = job_item.job;
        job.status = JobStatus::Running;
        job.updated_at = Utc::now();

        tracing::info!(
            "Worker {} processing job {} (type: {})",
            id,
            job.id,
            job.job_type
        );

        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        let success = rand::random::<f64>() > 0.3;

        if success {
            job.status = JobStatus::Completed;
            job.updated_at = Utc::now();
            tracing::info!("Worker {} completed job {}", id, job.id);
            let _ = job_item.result_tx.send(job);
        } else if job.retries < job.max_retries {
            job.retries += 1;
            job.status = JobStatus::Pending;
            job.updated_at = Utc::now();
            tracing::warn!(
                "Worker {} job {} failed, retry {}/{}",
                id,
                job.id,
                job.retries,
                job.max_retries
            );
            tokio::time::sleep(tokio::time::Duration::from_secs(2u64.pow(job.retries))).await;
            let _ = job_item.result_tx.send(job);
        } else {
            job.status = JobStatus::Failed;
            job.updated_at = Utc::now();
            tracing::error!("Worker {} job {} failed permanently", id, job.id);
            let _ = job_item.result_tx.send(job);
        }
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let num_workers: usize = std::env::var("NUM_WORKERS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4);

    let (job_tx, job_rx) = mpsc::channel::<JobWithSender>(100);
    let job_rx = Arc::new(Mutex::new(job_rx));
    let (shutdown_tx, shutdown_rx) = tokio::sync::watch::channel(false);

    let mut handles = vec![];
    for i in 0..num_workers {
        let rx = job_rx.clone();
        let shutdown = shutdown_rx.clone();
        handles.push(tokio::spawn(async move {
            worker(i, rx, shutdown).await;
        }));
    }

    let job_types = vec![
        "send_email", "process_data", "generate_report", "backup_db",
    ];

    let mut result_rxs = vec![];
    for (i, jt) in job_types.iter().enumerate() {
        let (result_tx, result_rx) = tokio::sync::oneshot::channel();
        let job = Job::new(jt.to_string(), format!("payload-{}", i));
        result_rxs.push(result_rx);
        let job_item = JobWithSender { job, result_tx };
        job_tx.send(job_item).await.unwrap();
    }
    drop(job_tx);

    let mut completed = 0u32;
    let mut failed = 0u32;
    for rx in result_rxs {
        match rx.await {
            Ok(job) => match job.status {
                JobStatus::Completed => completed += 1,
                JobStatus::Failed => failed += 1,
                _ => {}
            },
            Err(_) => {}
        }
    }

    shutdown_tx.send(true).unwrap();

    for handle in handles {
        let _ = handle.await;
    }

    tracing::info!(
        "All workers shut down. Completed: {}, Failed: {}",
        completed,
        failed
    );
}
