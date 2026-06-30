import { create } from "zustand";
import {
  cancelJob,
  clearFinishedJobs,
  enqueuePdfConversion,
  listJobs,
  retryJob,
  revealOutput,
  watchJobUpdates
} from "../lib/desktop";
import type { JobSnapshot, PdfConversionRequest, ToolId } from "../types";

interface JobsState {
  jobs: JobSnapshot[];
  loading: boolean;
  initialized: boolean;
  error?: string;
  initialize: () => Promise<void>;
  enqueue: (toolId: ToolId, request: PdfConversionRequest) => Promise<void>;
  cancel: (id: string) => Promise<void>;
  retry: (id: string) => Promise<void>;
  clearFinished: () => Promise<void>;
  reveal: (id: string) => Promise<void>;
}

export function mergeAndSortJobs(jobs: JobSnapshot[]): JobSnapshot[] {
  const unique = new Map<string, JobSnapshot>();
  for (const job of jobs) {
    const current = unique.get(job.id);
    if (!current) {
      unique.set(job.id, job);
      continue;
    }
    const currentUpdated = new Date(current.updatedAt).getTime();
    const candidateUpdated = new Date(job.updatedAt).getTime();
    if (
      candidateUpdated > currentUpdated ||
      (candidateUpdated === currentUpdated && job.progress > current.progress)
    ) {
      unique.set(job.id, job);
    }
  }
  return [...unique.values()].sort(
    (a, b) => new Date(b.createdAt).getTime() - new Date(a.createdAt).getTime()
  );
}

export const useJobsStore = create<JobsState>((set, get) => ({
  jobs: [],
  loading: false,
  initialized: false,
  initialize: async () => {
    if (get().initialized) return;
    // Claim initialization synchronously so React StrictMode cannot attach two
    // Tauri event listeners while the first listJobs request is still pending.
    set({ loading: true, initialized: true });
    try {
      const jobs = await listJobs();
      set({ jobs: mergeAndSortJobs(jobs), loading: false });
      await watchJobUpdates((updated) => {
        const existing = get().jobs;
        const next = existing.some((job) => job.id === updated.id)
          ? existing.map((job) => (job.id === updated.id ? updated : job))
          : [updated, ...existing];
        set({ jobs: mergeAndSortJobs(next) });
      });
    } catch (error) {
      set({ loading: false, initialized: false, error: String(error) });
    }
  },
  enqueue: async (toolId, request) => {
    set({ loading: true, error: undefined });
    try {
      const created = await enqueuePdfConversion(toolId, request);
      set({ jobs: mergeAndSortJobs([...created, ...get().jobs]), loading: false });
    } catch (error) {
      set({ error: String(error), loading: false });
      throw error;
    }
  },
  cancel: async (id) => cancelJob(id),
  retry: async (id) => retryJob(id),
  clearFinished: async () => {
    await clearFinishedJobs();
    set({
      jobs: get().jobs.filter(
        (job) => !["completed", "failed", "cancelled"].includes(job.status)
      )
    });
  },
  reveal: async (id) => revealOutput(id)
}));
