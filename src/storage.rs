use crate::models::{JobError, JobRecord, JobStatus};
use chrono::Utc;
use std::{
    fs,
    path::{Path, PathBuf},
};

const HISTORY_LIMIT: usize = 100;

pub(crate) fn history_path(root: &Path) -> PathBuf {
    root.join("jobs.json")
}

pub(crate) fn load_history(root: &Path) -> Vec<JobRecord> {
    let Ok(contents) = fs::read_to_string(history_path(root)) else {
        return Vec::new();
    };
    let Ok(mut records) = serde_json::from_str::<Vec<JobRecord>>(&contents) else {
        return Vec::new();
    };
    for record in &mut records {
        if !record.snapshot.status.is_finished() {
            record.snapshot.status = JobStatus::Failed;
            record.snapshot.stage = Some("interrupted".into());
            record.snapshot.error = Some(JobError {
                code: "APP_INTERRUPTED".into(),
                message: "应用在任务完成前退出，可重试此任务。".into(),
            });
            record.snapshot.updated_at = Utc::now();
        }
    }
    records.truncate(HISTORY_LIMIT);
    records
}

pub(crate) fn save_history(path: &Path, records: &[JobRecord]) -> Result<(), String> {
    let limited: Vec<JobRecord> = records
        .iter()
        .take(HISTORY_LIMIT)
        .cloned()
        .map(|mut record| {
            record.request.password = None;
            record
        })
        .collect();
    let bytes = serde_json::to_vec_pretty(&limited).map_err(|error| error.to_string())?;
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, bytes).map_err(|error| error.to_string())?;
    if path.exists() {
        fs::remove_file(path).map_err(|error| error.to_string())?;
    }
    fs::rename(temporary, path).map_err(|error| error.to_string())
}
