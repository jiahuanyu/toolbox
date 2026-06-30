mod jobs;
mod models;
mod storage;

use jobs::JobManager;
use models::{JobSnapshot, PdfConversionRequest};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

#[tauri::command]
async fn enqueue_pdf_to_word(
    manager: State<'_, JobManager>,
    request: PdfConversionRequest,
) -> Result<Vec<JobSnapshot>, String> {
    manager.enqueue(request, "pdf-to-word", "docx").await
}

#[tauri::command]
async fn enqueue_pdf_to_markdown(
    manager: State<'_, JobManager>,
    request: PdfConversionRequest,
) -> Result<Vec<JobSnapshot>, String> {
    manager.enqueue(request, "pdf-to-markdown", "md").await
}

#[tauri::command]
async fn enqueue_image_to_text(
    manager: State<'_, JobManager>,
    request: PdfConversionRequest,
) -> Result<Vec<JobSnapshot>, String> {
    manager.enqueue(request, "image-to-text", "txt").await
}

#[tauri::command]
async fn list_jobs(manager: State<'_, JobManager>) -> Result<Vec<JobSnapshot>, String> {
    Ok(manager.snapshots().await)
}

#[tauri::command]
async fn cancel_job(manager: State<'_, JobManager>, id: String) -> Result<(), String> {
    manager.cancel(&id).await
}

#[tauri::command]
async fn retry_job(manager: State<'_, JobManager>, id: String) -> Result<(), String> {
    manager.retry(&id).await
}

#[tauri::command]
async fn clear_finished_jobs(manager: State<'_, JobManager>) -> Result<(), String> {
    manager.clear_finished().await
}

#[tauri::command]
async fn reveal_output(
    app: AppHandle,
    manager: State<'_, JobManager>,
    id: String,
) -> Result<(), String> {
    let path = manager.output_path(&id).await?;
    if !path.exists() {
        return Err("输出文件不存在，可能已被移动或删除。".into());
    }
    app.opener()
        .reveal_item_in_dir(path)
        .map_err(|error| error.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let manager = JobManager::load(app.handle().clone())
                .map_err(|error| std::io::Error::other(error))?;
            manager.start();
            app.manage(manager);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            enqueue_pdf_to_word,
            enqueue_pdf_to_markdown,
            enqueue_image_to_text,
            list_jobs,
            cancel_job,
            retry_job,
            clear_finished_jobs,
            reveal_output
        ])
        .run(tauri::generate_context!())
        .expect("error while running Toolbox");
}
