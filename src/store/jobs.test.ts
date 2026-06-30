import { describe, expect, it } from "vitest";
import { mergeAndSortJobs } from "./jobs";
import type { JobSnapshot } from "../types";

function job(id: string, createdAt: string, progress = 0): JobSnapshot {
  return {
    id,
    toolId: "pdf-to-word",
    inputPath: `${id}.pdf`,
    status: "queued",
    progress,
    createdAt,
    updatedAt: createdAt
  };
}

describe("job list merging", () => {
  it("deduplicates enqueue responses and early update events by job id", () => {
    const fromEvent = job("same-job", "2026-06-29T05:00:00Z", 20);
    const fromCommand = job("same-job", "2026-06-29T05:00:00Z", 0);

    const result = mergeAndSortJobs([fromCommand, fromEvent]);

    expect(result).toHaveLength(1);
    expect(result[0].progress).toBe(20);
  });

  it("sorts unique jobs newest first", () => {
    const result = mergeAndSortJobs([
      job("older", "2026-06-29T05:00:00Z"),
      job("newer", "2026-06-29T06:00:00Z")
    ]);
    expect(result.map((item) => item.id)).toEqual(["newer", "older"]);
  });
});
