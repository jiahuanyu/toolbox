use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfConversionRequest {
    pub input_paths: Vec<String>,
    pub output_directory: String,
    pub overwrite: bool,
    pub ocr_mode: OcrMode,
    pub ocr_languages: Vec<OcrLanguage>,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub embed_images: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OcrMode {
    Auto,
    Always,
    Never,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum OcrLanguage {
    #[serde(rename = "chi_sim")]
    SimplifiedChinese,
    #[serde(rename = "eng")]
    English,
}

impl OcrLanguage {
    pub fn as_sidecar_value(self) -> &'static str {
        match self {
            Self::SimplifiedChinese => "chi_sim",
            Self::English => "eng",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    Queued,
    Analyzing,
    Converting,
    Ocr,
    Writing,
    Completed,
    Failed,
    Cancelled,
}

impl JobStatus {
    pub fn is_finished(self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Cancelled)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobError {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobSnapshot {
    pub id: String,
    pub tool_id: String,
    pub input_path: String,
    pub output_path: Option<String>,
    pub status: JobStatus,
    pub stage: Option<String>,
    pub progress: f64,
    pub error: Option<JobError>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SingleJobRequest {
    pub input_path: String,
    pub output_path: String,
    pub overwrite: bool,
    pub ocr_mode: OcrMode,
    pub ocr_languages: Vec<OcrLanguage>,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub embed_images: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobRecord {
    pub snapshot: JobSnapshot,
    pub request: SingleJobRequest,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SidecarRequest<'a> {
    pub protocol_version: u8,
    pub job_id: &'a str,
    pub operation: &'a str,
    pub input_path: &'a str,
    pub output_path: &'a str,
    pub overwrite: bool,
    pub ocr_mode: OcrMode,
    pub ocr_languages: Vec<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<&'a str>,
    pub embed_images: bool,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum SidecarMessage {
    #[serde(rename_all = "camelCase")]
    Progress {
        job_id: String,
        stage: String,
        progress: f64,
    },
    #[serde(rename_all = "camelCase")]
    Completed { job_id: String, output_path: String },
    #[serde(rename_all = "camelCase")]
    Failed { job_id: String, error: JobError },
}

#[cfg(test)]
mod tests {
    use super::JobStatus;

    #[test]
    fn only_terminal_states_are_finished() {
        assert!(JobStatus::Completed.is_finished());
        assert!(JobStatus::Failed.is_finished());
        assert!(JobStatus::Cancelled.is_finished());
        assert!(!JobStatus::Queued.is_finished());
        assert!(!JobStatus::Ocr.is_finished());
    }
}
