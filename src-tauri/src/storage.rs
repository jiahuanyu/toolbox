use crate::models::{JobError, JobRecord, JobStatus};
use chrono::Utc;
use std::{
    fs,
    path::{Path, PathBuf},
};
use tauri::{AppHandle, Manager};

const HISTORY_FILE: &str = "jobs.json";
const HISTORY_LIMIT: usize = 100;

pub fn history_path(app: &AppHandle) -> Result<PathBuf, String> {
    let root = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?;
    fs::create_dir_all(&root).map_err(|error| error.to_string())?;
    Ok(root.join(HISTORY_FILE))
}

pub fn load_history(app: &AppHandle) -> Vec<JobRecord> {
    let Ok(path) = history_path(app) else {
        return Vec::new();
    };
    let Ok(contents) = fs::read_to_string(path) else {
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

pub fn save_history(path: &Path, records: &[JobRecord]) -> Result<(), String> {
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
