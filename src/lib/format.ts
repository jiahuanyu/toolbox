import type { JobStatus } from "../types";
import { t } from "../i18n";

export function fileName(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).pop() ?? path;
}

export function formatTime(value: string): string {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return "";
  return new Intl.DateTimeFormat("zh-CN", {
    hour: "2-digit",
    minute: "2-digit",
    month: "numeric",
    day: "numeric"
  }).format(date);
}

export function statusLabel(status: JobStatus): string {
  return t(`tasks.status.${status}` as Parameters<typeof t>[0]);
}

export function isFinished(status: JobStatus): boolean {
  return status === "completed" || status === "failed" || status === "cancelled";
}

export function isActive(status: JobStatus): boolean {
  return !isFinished(status) && status !== "queued";
}
