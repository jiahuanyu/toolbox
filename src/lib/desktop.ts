import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import type { JobSnapshot, PdfConversionRequest, ToolId } from "../types";

export const inDesktopApp = isTauri();

export async function selectPdfFiles(): Promise<string[]> {
  if (!inDesktopApp) return [];
  const selected = await open({
    multiple: true,
    directory: false,
    filters: [{ name: "PDF", extensions: ["pdf"] }]
  });
  if (!selected) return [];
  return Array.isArray(selected) ? selected : [selected];
}

export async function selectImageFiles(): Promise<string[]> {
  if (!inDesktopApp) return [];
  const selected = await open({
    multiple: true,
    directory: false,
    filters: [{ name: "图片", extensions: ["png", "jpg", "jpeg", "webp", "bmp", "tif", "tiff"] }]
  });
  if (!selected) return [];
  return Array.isArray(selected) ? selected : [selected];
}

export async function selectOutputDirectory(): Promise<string | null> {
  if (!inDesktopApp) return null;
  const selected = await open({ multiple: false, directory: true });
  return typeof selected === "string" ? selected : null;
}

export async function enqueuePdfConversion(
  toolId: ToolId,
  request: PdfConversionRequest
): Promise<JobSnapshot[]> {
  const command =
    toolId === "pdf-to-markdown"
      ? "enqueue_pdf_to_markdown"
      : toolId === "image-to-text"
        ? "enqueue_image_to_text"
        : "enqueue_pdf_to_word";
  return invoke(command, { request });
}

export async function listJobs(): Promise<JobSnapshot[]> {
  if (!inDesktopApp) return [];
  return invoke("list_jobs");
}

export async function cancelJob(id: string): Promise<void> {
  await invoke("cancel_job", { id });
}

export async function retryJob(id: string): Promise<void> {
  await invoke("retry_job", { id });
}

export async function clearFinishedJobs(): Promise<void> {
  await invoke("clear_finished_jobs");
}

export async function revealOutput(id: string): Promise<void> {
  await invoke("reveal_output", { id });
}

export async function watchJobUpdates(
  callback: (job: JobSnapshot) => void
): Promise<UnlistenFn> {
  if (!inDesktopApp) return () => undefined;
  return listen<JobSnapshot>("job://updated", (event) => callback(event.payload));
}
