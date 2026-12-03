use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use chrono::Utc;
use uuid::Uuid;

use crate::error::CoreError;
use crate::models::{JobInfo, JobStatus};

#[derive(Clone, Default)]
pub struct CancellationToken {
    cancelled: Arc<AtomicBool>,
}

impl CancellationToken {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
}

struct JobEntry {
    info: JobInfo,
    token: CancellationToken,
}

#[derive(Clone, Default)]
pub struct JobRegistry {
    jobs: Arc<Mutex<HashMap<String, JobEntry>>>,
}

impl JobRegistry {
    pub fn create_job(&self, kind: &str, total: u64, message: &str) -> (JobInfo, CancellationToken) {
        let now = Utc::now().to_rfc3339();
        let id = Uuid::new_v4().to_string();
        let info = JobInfo {
            id: id.clone(),
            kind: kind.to_string(),
            status: JobStatus::Queued,
            current: 0,
            total,
            message: message.to_string(),
            created_at: now.clone(),
            updated_at: now,
        };
        let token = CancellationToken::default();
        let mut guard = self.jobs.lock().expect("job registry mutex poisoned");
        guard.insert(
            id,
            JobEntry {
                info: info.clone(),
                token: token.clone(),
            },
        );
        (info, token)
    }

    pub fn update_progress(
        &self,
        job_id: &str,
        status: JobStatus,
        current: u64,
        total: u64,
        message: &str,
    ) -> Result<JobInfo, CoreError> {
        let mut guard = self.jobs.lock().expect("job registry mutex poisoned");
        let entry = guard
            .get_mut(job_id)
            .ok_or_else(|| CoreError::JobNotFound(job_id.to_string()))?;
        entry.info.status = status;
        entry.info.current = current;
        entry.info.total = total;
        entry.info.message = message.to_string();
        entry.info.updated_at = Utc::now().to_rfc3339();
        Ok(entry.info.clone())
    }

    pub fn cancel_job(&self, job_id: &str) -> Result<JobInfo, CoreError> {
        let mut guard = self.jobs.lock().expect("job registry mutex poisoned");
        let entry = guard
            .get_mut(job_id)
            .ok_or_else(|| CoreError::JobNotFound(job_id.to_string()))?;
        entry.token.cancel();
        entry.info.status = JobStatus::Cancelled;
        entry.info.message = "Cancelled by user".to_string();
        entry.info.updated_at = Utc::now().to_rfc3339();
        Ok(entry.info.clone())
    }

    pub fn list_jobs(&self) -> Vec<JobInfo> {
        let guard = self.jobs.lock().expect("job registry mutex poisoned");
        let mut items: Vec<JobInfo> = guard.values().map(|e| e.info.clone()).collect();
        items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        items
    }
}
