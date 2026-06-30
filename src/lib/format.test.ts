import { describe, expect, it } from "vitest";
import { fileName, isFinished, statusLabel } from "./format";

describe("format helpers", () => {
  it("extracts file names on both supported platforms", () => {
    expect(fileName("C:\\docs\\input.pdf")).toBe("input.pdf");
    expect(fileName("/home/user/input.pdf")).toBe("input.pdf");
  });

  it("maps terminal states and labels", () => {
    expect(isFinished("completed")).toBe(true);
    expect(isFinished("converting")).toBe(false);
    expect(statusLabel("ocr")).toBe("正在识别文字");
  });
});
