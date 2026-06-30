import { describe, expect, it } from "vitest";
import { getTool, toolRegistry } from "./registry";
import { hasTranslation } from "../i18n";

describe("tool registry", () => {
  it("registers unique tools with translated labels", () => {
    const ids = toolRegistry.map((tool) => tool.id);
    expect(new Set(ids).size).toBe(ids.length);
    for (const tool of toolRegistry) {
      expect(hasTranslation(tool.nameKey)).toBe(true);
      expect(hasTranslation(tool.descriptionKey)).toBe(true);
      expect(hasTranslation(tool.categoryKey)).toBe(true);
    }
  });

  it("finds the PDF to Word tool", () => {
    expect(getTool("pdf-to-word")?.executor).toBe("pdf-to-word");
  });

  it("registers the PDF to Markdown tool", () => {
    const tool = getTool("pdf-to-markdown");
    expect(tool?.executor).toBe("pdf-to-markdown");
    expect(tool?.outputFormats).toEqual([".md"]);
  });
});
