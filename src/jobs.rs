use crate::{
    app_data_dir,
    models::{
        ConversionRequest, JobError, JobRecord, JobSnapshot, JobStatus, SidecarMessage,
        SidecarRequest, SingleJobRequest,
    },
    storage,
};
use chrono::Utc;
use encoding_rs::GBK;
use serde::Serialize;
use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
    fmt::Write as _,
    path::{Path, PathBuf},
    process::Stdio,
    sync::Arc,
};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::{Child, Command},
    runtime::Runtime,
    sync::{Mutex, Notify, broadcast, oneshot},
};
use uuid::Uuid;

const HISTORY_LIMIT: usize = 100;

#[derive(Clone)]
struct JobManager {
    jobs: Arc<Mutex<Vec<JobRecord>>>,
    active: Arc<Mutex<HashMap<String, Arc<Mutex<Child>>>>>,
    notify: Arc<Notify>,
    history_path: PathBuf,
    sidecar_path: PathBuf,
    events: broadcast::Sender<JobSnapshot>,
}

#[derive(Clone)]
pub struct JobService {
    runtime: Arc<Runtime>,
    manager: JobManager,
}

impl JobService {
    pub fn load(sidecar_path: PathBuf) -> Result<Self, String> {
        let root = app_data_dir()?;
        std::fs::create_dir_all(&root).map_err(|error| error.to_string())?;
        let runtime = Arc::new(Runtime::new().map_err(|error| error.to_string())?);
        let (events, _) = broadcast::channel(256);
        let manager = JobManager {
            jobs: Arc::new(Mutex::new(storage::load_history(&root))),
            active: Arc::new(Mutex::new(HashMap::new())),
            notify: Arc::new(Notify::new()),
            history_path: storage::history_path(&root),
            sidecar_path,
            events,
        };
        runtime.spawn(manager.clone().worker_loop());
        Ok(Self { runtime, manager })
    }

    pub fn snapshots(&self) -> Vec<JobSnapshot> {
        self.runtime.block_on(self.manager.snapshots())
    }

    pub fn subscribe(&self) -> broadcast::Receiver<JobSnapshot> {
        self.manager.events.subscribe()
    }

    pub fn enqueue(
        &self,
        request: ConversionRequest,
        tool_id: &'static str,
        output_extension: &'static str,
    ) -> oneshot::Receiver<Result<Vec<JobSnapshot>, String>> {
        let (sender, receiver) = oneshot::channel();
        let manager = self.manager.clone();
        self.runtime.spawn(async move {
            let _ = sender.send(manager.enqueue(request, tool_id, output_extension).await);
        });
        receiver
    }

    pub fn cancel(&self, id: String) -> oneshot::Receiver<Result<(), String>> {
        self.spawn_action(move |manager| async move { manager.cancel(&id).await })
    }

    pub fn retry(&self, id: String) -> oneshot::Receiver<Result<(), String>> {
        self.spawn_action(move |manager| async move { manager.retry(&id).await })
    }

    pub fn clear_finished(&self) -> oneshot::Receiver<Result<(), String>> {
        self.spawn_action(|manager| async move { manager.clear_finished().await })
    }

    fn spawn_action<F, Fut>(&self, action: F) -> oneshot::Receiver<Result<(), String>>
    where
        F: FnOnce(JobManager) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = Result<(), String>> + Send + 'static,
    {
        let (sender, receiver) = oneshot::channel();
        let manager = self.manager.clone();
        self.runtime.spawn(async move {
            let _ = sender.send(action(manager).await);
        });
        receiver
    }

    pub fn output_path(&self, id: &str) -> Result<PathBuf, String> {
        self.runtime.block_on(self.manager.output_path(id))
    }
}

impl JobManager {
    async fn enqueue(
        &self,
        request: ConversionRequest,
        tool_id: &'static str,
        output_extension: &'static str,
    ) -> Result<Vec<JobSnapshot>, String> {
        validate_batch_request(&request, tool_id)?;
        let mut jobs = self.jobs.lock().await;
        let mut reserved: HashSet<PathBuf> = jobs
            .iter()
            .filter_map(|job| job.snapshot.output_path.as_ref())
            .map(PathBuf::from)
            .collect();
        let now = Utc::now();
        let mut created = Vec::with_capacity(request.input_paths.len());

        for input_path in request.input_paths {
            let output_path = allocate_output_path(
                Path::new(&input_path),
                Path::new(&request.output_directory),
                request.overwrite,
                &reserved,
                output_extension,
            )?;
            reserved.insert(output_path.clone());
            let id = Uuid::new_v4().to_string();
            let snapshot = JobSnapshot {
                id: id.clone(),
                tool_id: tool_id.into(),
                input_path: input_path.clone(),
                output_path: Some(output_path.to_string_lossy().into_owned()),
                status: JobStatus::Queued,
                stage: Some("queued".into()),
                progress: 0.0,
                error: None,
                created_at: now,
                updated_at: now,
            };
            jobs.insert(
                0,
                JobRecord {
                    snapshot: snapshot.clone(),
                    request: SingleJobRequest {
                        input_path,
                        output_path: output_path.to_string_lossy().into_owned(),
                        overwrite: request.overwrite,
                        ocr_mode: request.ocr_mode,
                        ocr_languages: request.ocr_languages.clone(),
                        password: request.password.clone(),
                        embed_images: request.embed_images,
                    },
                },
            );
            created.push(snapshot);
        }
        jobs.truncate(HISTORY_LIMIT);
        self.persist_locked(&jobs)?;
        drop(jobs);
        for job in &created {
            self.emit(job);
        }
        self.notify.notify_one();
        Ok(created)
    }

    async fn snapshots(&self) -> Vec<JobSnapshot> {
        self.jobs
            .lock()
            .await
            .iter()
            .map(|record| record.snapshot.clone())
            .collect()
    }

    async fn cancel(&self, id: &str) -> Result<(), String> {
        if let Some(child) = self.active.lock().await.remove(id) {
            let _ = child.lock().await.start_kill();
        }
        if let Some(partial) = self.partial_path(id).await {
            let _ = std::fs::remove_file(partial);
        }
        let result = self
            .update(id, |snapshot| {
                if !snapshot.status.is_finished() {
                    snapshot.status = JobStatus::Cancelled;
                    snapshot.stage = Some("cancelled".into());
                    snapshot.error = None;
                }
            })
            .await;
        self.clear_secret(id).await;
        result
    }

    async fn retry(&self, id: &str) -> Result<(), String> {
        self.update(id, |snapshot| {
            if matches!(snapshot.status, JobStatus::Failed | JobStatus::Cancelled) {
                snapshot.status = JobStatus::Queued;
                snapshot.stage = Some("queued".into());
                snapshot.progress = 0.0;
                snapshot.error = None;
            }
        })
        .await?;
        self.notify.notify_one();
        Ok(())
    }

    async fn clear_finished(&self) -> Result<(), String> {
        let mut jobs = self.jobs.lock().await;
        jobs.retain(|record| !record.snapshot.status.is_finished());
        self.persist_locked(&jobs)
    }

    async fn output_path(&self, id: &str) -> Result<PathBuf, String> {
        self.jobs
            .lock()
            .await
            .iter()
            .find(|record| record.snapshot.id == id)
            .and_then(|record| record.snapshot.output_path.as_ref())
            .map(PathBuf::from)
            .ok_or_else(|| "找不到任务输出文件".into())
    }

    async fn partial_path(&self, id: &str) -> Option<PathBuf> {
        let jobs = self.jobs.lock().await;
        let record = jobs.iter().find(|record| record.snapshot.id == id)?;
        let output = PathBuf::from(&record.request.output_path);
        let name = output.file_name()?.to_string_lossy();
        let extension = output.extension()?.to_string_lossy();
        Some(output.with_file_name(format!(".{name}.{id}.partial.{extension}")))
    }

    async fn worker_loop(self) {
        loop {
            let next = {
                let jobs = self.jobs.lock().await;
                jobs.iter()
                    .rev()
                    .find(|record| record.snapshot.status == JobStatus::Queued)
                    .cloned()
            };
            let Some(record) = next else {
                self.notify.notified().await;
                continue;
            };
            if self
                .update(&record.snapshot.id, |snapshot| {
                    if snapshot.status == JobStatus::Queued {
                        snapshot.status = JobStatus::Analyzing;
                        snapshot.stage = Some("analyzing".into());
                        snapshot.progress = 1.0;
                    }
                })
                .await
                .is_err()
            {
                continue;
            }
            if let Err(error) = self.execute(&record).await {
                let _ = self
                    .fail_if_active(
                        &record.snapshot.id,
                        JobError {
                            code: "SIDECAR_ERROR".into(),
                            message: error,
                        },
                    )
                    .await;
            }
        }
    }

    async fn execute(&self, record: &JobRecord) -> Result<(), String> {
        if !self.sidecar_path.is_file() {
            return Err(format!("找不到转换引擎：{}", self.sidecar_path.display()));
        }
        let mut child = Command::new(&self.sidecar_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map_err(|error| format!("无法启动转换引擎：{error}"))?;
        let mut stdin = child.stdin.take().ok_or("无法连接转换引擎输入")?;
        let stdout = child.stdout.take().ok_or("无法连接转换引擎输出")?;
        let sidecar_request = SidecarRequest {
            protocol_version: 1,
            job_id: &record.snapshot.id,
            operation: &record.snapshot.tool_id,
            input_path: &record.request.input_path,
            output_path: &record.request.output_path,
            overwrite: record.request.overwrite,
            ocr_mode: record.request.ocr_mode,
            ocr_languages: record
                .request
                .ocr_languages
                .iter()
                .map(|language| language.as_sidecar_value())
                .collect(),
            password: record.request.password.as_deref(),
            embed_images: record.request.embed_images,
        };
        let payload = serialize_ascii_json_line(&sidecar_request)?;
        stdin
            .write_all(&payload)
            .await
            .map_err(|error| error.to_string())?;
        stdin.flush().await.map_err(|error| error.to_string())?;

        let child = Arc::new(Mutex::new(child));
        self.active
            .lock()
            .await
            .insert(record.snapshot.id.clone(), child.clone());

        let mut reader = BufReader::new(stdout);
        let mut line = Vec::new();
        let mut terminal_message = false;
        loop {
            line.clear();
            let read = reader
                .read_until(b'\n', &mut line)
                .await
                .map_err(|error| error.to_string())?;
            if read == 0 {
                break;
            }
            let decoded = decode_sidecar_output(&line);
            if decoded.trim().is_empty() {
                continue;
            }
            let Ok(message) = serde_json::from_str::<SidecarMessage>(&decoded) else {
                continue;
            };
            terminal_message = self.handle_sidecar_message(message).await?;
            if terminal_message {
                break;
            }
        }

        self.active.lock().await.remove(&record.snapshot.id);
        let _ = child.lock().await.start_kill();
        if !terminal_message
            && self.current_status(&record.snapshot.id).await != Some(JobStatus::Cancelled)
        {
            return Err("转换进程意外退出。".into());
        }
        Ok(())
    }

    async fn current_status(&self, id: &str) -> Option<JobStatus> {
        self.jobs
            .lock()
            .await
            .iter()
            .find(|record| record.snapshot.id == id)
            .map(|record| record.snapshot.status)
    }

    async fn handle_sidecar_message(&self, message: SidecarMessage) -> Result<bool, String> {
        match message {
            SidecarMessage::Progress {
                job_id,
                stage,
                progress,
            } => {
                self.update(&job_id, |snapshot| {
                    snapshot.stage = Some(stage.clone());
                    snapshot.status = match stage.as_str() {
                        "analyzing" => JobStatus::Analyzing,
                        "ocr" => JobStatus::Ocr,
                        "writing" => JobStatus::Writing,
                        _ => JobStatus::Converting,
                    };
                    snapshot.progress = progress.clamp(0.0, 100.0);
                })
                .await?;
                Ok(false)
            }
            SidecarMessage::Completed {
                job_id,
                output_path,
            } => {
                self.update(&job_id, |snapshot| {
                    snapshot.status = JobStatus::Completed;
                    snapshot.stage = Some("completed".into());
                    snapshot.progress = 100.0;
                    snapshot.output_path = Some(output_path.clone());
                    snapshot.error = None;
                })
                .await?;
                self.clear_secret(&job_id).await;
                Ok(true)
            }
            SidecarMessage::Failed { job_id, error } => {
                self.fail_if_active(&job_id, error).await?;
                Ok(true)
            }
        }
    }

    async fn fail_if_active(&self, id: &str, error: JobError) -> Result<(), String> {
        let result = self
            .update(id, |snapshot| {
                if snapshot.status != JobStatus::Cancelled {
                    snapshot.status = JobStatus::Failed;
                    snapshot.stage = Some("failed".into());
                    snapshot.error = Some(error.clone());
                }
            })
            .await;
        self.clear_secret(id).await;
        result
    }

    async fn clear_secret(&self, id: &str) {
        if let Some(record) = self
            .jobs
            .lock()
            .await
            .iter_mut()
            .find(|record| record.snapshot.id == id)
        {
            record.request.password = None;
        }
    }

    async fn update<F>(&self, id: &str, apply: F) -> Result<(), String>
    where
        F: FnOnce(&mut JobSnapshot),
    {
        let mut jobs = self.jobs.lock().await;
        let snapshot = jobs
            .iter_mut()
            .find(|record| record.snapshot.id == id)
            .map(|record| {
                apply(&mut record.snapshot);
                record.snapshot.updated_at = Utc::now();
                record.snapshot.clone()
            })
            .ok_or_else(|| "找不到指定任务".to_string())?;
        self.persist_locked(&jobs)?;
        drop(jobs);
        self.emit(&snapshot);
        Ok(())
    }

    fn emit(&self, snapshot: &JobSnapshot) {
        let _ = self.events.send(snapshot.clone());
    }

    fn persist_locked(&self, jobs: &[JobRecord]) -> Result<(), String> {
        storage::save_history(&self.history_path, jobs)
    }
}

pub fn locate_sidecar() -> PathBuf {
    if let Some(path) = std::env::var_os("TOOLBOX_CONVERTER") {
        return PathBuf::from(path);
    }
    let directory = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    #[cfg(target_os = "windows")]
    let names = [
        "toolbox-converter.exe",
        "toolbox-converter-x86_64-pc-windows-msvc.exe",
    ];
    #[cfg(not(target_os = "windows"))]
    let names = [
        "toolbox-converter",
        "toolbox-converter-x86_64-unknown-linux-gnu",
    ];
    sidecar_candidates(&directory, &names)
        .into_iter()
        .find(|path| path.is_file())
        .unwrap_or_else(|| directory.join(names[0]))
}

fn sidecar_candidates(directory: &Path, names: &[&str]) -> Vec<PathBuf> {
    let mut candidates = names
        .iter()
        .map(|name| directory.join(name))
        .collect::<Vec<_>>();
    for ancestor in directory.ancestors().take(4) {
        for name in names {
            candidates.push(ancestor.join("binaries").join(name));
        }
        candidates.push(ancestor.join("converter").join("dist").join(names[0]));
    }
    candidates
}

fn serialize_ascii_json_line<T: Serialize>(value: &T) -> Result<Vec<u8>, String> {
    let json = serde_json::to_string(value).map_err(|error| error.to_string())?;
    let mut ascii = String::with_capacity(json.len() + 1);
    for character in json.chars() {
        if character.is_ascii() {
            ascii.push(character);
        } else {
            let codepoint = character as u32;
            if codepoint <= 0xffff {
                write!(ascii, "\\u{codepoint:04x}").map_err(|error| error.to_string())?;
            } else {
                let supplementary = codepoint - 0x1_0000;
                let high = 0xd800 + (supplementary >> 10);
                let low = 0xdc00 + (supplementary & 0x3ff);
                write!(ascii, "\\u{high:04x}\\u{low:04x}").map_err(|error| error.to_string())?;
            }
        }
    }
    ascii.push('\n');
    Ok(ascii.into_bytes())
}

fn decode_sidecar_output(bytes: &[u8]) -> Cow<'_, str> {
    match std::str::from_utf8(bytes) {
        Ok(text) => Cow::Borrowed(text),
        Err(_) => {
            let (decoded, _, _) = GBK.decode(bytes);
            decoded
        }
    }
}

fn validate_batch_request(request: &ConversionRequest, tool_id: &str) -> Result<(), String> {
    if request.input_paths.is_empty() {
        return Err("请至少选择一个输入文件。".into());
    }
    if request.ocr_languages.is_empty() {
        return Err("请至少选择一种 OCR 语言。".into());
    }
    let output = Path::new(&request.output_directory);
    if !output.is_dir() {
        return Err("输出目录不存在。".into());
    }
    let supported_extensions: &[&str] = if tool_id == "image-to-text" {
        &["png", "jpg", "jpeg", "webp", "bmp", "tif", "tiff"]
    } else {
        &["pdf"]
    };
    for input in &request.input_paths {
        let path = Path::new(input);
        if !path.is_file() {
            return Err(format!("找不到输入文件：{}", path.display()));
        }
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .map(str::to_lowercase);
        if !extension
            .as_deref()
            .is_some_and(|value| supported_extensions.contains(&value))
        {
            return Err(format!("不支持该文件格式：{}", path.display()));
        }
    }
    Ok(())
}

fn allocate_output_path(
    input: &Path,
    output_directory: &Path,
    overwrite: bool,
    reserved: &HashSet<PathBuf>,
    output_extension: &str,
) -> Result<PathBuf, String> {
    let stem = input
        .file_stem()
        .and_then(|value| value.to_str())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "输入文件名无效".to_string())?;
    let base = output_directory.join(format!("{stem}.{output_extension}"));
    if overwrite || (!base.exists() && !reserved.contains(&base)) {
        return Ok(base);
    }
    for suffix in 1..10_000 {
        let candidate = output_directory.join(format!("{stem} ({suffix}).{output_extension}"));
        if !candidate.exists() && !reserved.contains(&candidate) {
            return Ok(candidate);
        }
    }
    Err("无法分配输出文件名".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use encoding_rs::GBK;
    use tempfile::tempdir;

    #[test]
    fn output_names_avoid_files_and_reserved_jobs() {
        let root = tempdir().unwrap();
        let input = root.path().join("报告.pdf");
        std::fs::write(&input, b"%PDF-1.7").unwrap();
        std::fs::write(root.path().join("报告.docx"), b"existing").unwrap();
        let mut reserved = HashSet::new();
        reserved.insert(root.path().join("报告 (1).docx"));
        let output = allocate_output_path(&input, root.path(), false, &reserved, "docx").unwrap();
        assert_eq!(output, root.path().join("报告 (2).docx"));
    }

    #[test]
    fn sidecar_requests_round_trip_unicode_as_ascii() {
        #[derive(Serialize)]
        struct Message<'a> {
            path: &'a str,
        }
        let bytes = serialize_ascii_json_line(&Message {
            path: "C:\\开发文档\\输入.pdf",
        })
        .unwrap();
        assert!(bytes.is_ascii());
        let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(value["path"], "C:\\开发文档\\输入.pdf");
    }

    #[test]
    fn sidecar_output_accepts_legacy_gbk_errors() {
        let (encoded, _, _) = GBK.encode("找不到输入 PDF 文件。");
        assert_eq!(decode_sidecar_output(&encoded), "找不到输入 PDF 文件。");
    }

    #[test]
    fn sidecar_candidates_include_development_and_packaged_locations() {
        let executable_directory = Path::new("workspace").join("target").join("debug");
        let names = ["toolbox-converter.exe", "toolbox-converter-triple.exe"];
        let candidates = sidecar_candidates(&executable_directory, &names);
        assert!(candidates.contains(&executable_directory.join(names[0])));
        assert!(
            candidates.contains(
                &Path::new("workspace")
                    .join("converter")
                    .join("dist")
                    .join(names[0])
            )
        );
        assert!(candidates.contains(&Path::new("workspace").join("binaries").join(names[1])));
    }
}
