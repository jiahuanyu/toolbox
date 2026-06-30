import type { ToolManifest } from "../types";

export const toolRegistry: readonly ToolManifest[] = [
  {
    id: "pdf-to-word",
    nameKey: "tool.pdfToWord.name",
    descriptionKey: "tool.pdfToWord.description",
    category: "document",
    categoryKey: "tool.pdfToWord.badge",
    route: "pdf-to-word",
    executor: "pdf-to-word",
    inputFormats: [".pdf"],
    outputFormats: [".docx"],
    accent: "violet"
  },
  {
    id: "pdf-to-markdown",
    nameKey: "tool.pdfToMarkdown.name",
    descriptionKey: "tool.pdfToMarkdown.description",
    category: "document",
    categoryKey: "tool.pdfToMarkdown.badge",
    route: "pdf-to-markdown",
    executor: "pdf-to-markdown",
    inputFormats: [".pdf"],
    outputFormats: [".md"],
    accent: "emerald"
  },
  {
    id: "image-to-text",
    nameKey: "tool.imageToText.name",
    descriptionKey: "tool.imageToText.description",
    category: "image",
    categoryKey: "tool.imageToText.badge",
    route: "image-to-text",
    executor: "image-to-text",
    inputFormats: [".png", ".jpg", ".jpeg", ".webp", ".bmp", ".tif", ".tiff"],
    outputFormats: [".txt"],
    accent: "blue"
  },
  {
    id: "hex-to-text",
    nameKey: "tool.hexToText.name",
    descriptionKey: "tool.hexToText.description",
    category: "developer",
    categoryKey: "tool.hexToText.badge",
    route: "hex-to-text",
    executor: "browser",
    inputFormats: [],
    outputFormats: [],
    accent: "amber"
  },
  {
    id: "text-to-hex",
    nameKey: "tool.textToHex.name",
    descriptionKey: "tool.textToHex.description",
    category: "developer",
    categoryKey: "tool.textToHex.badge",
    route: "text-to-hex",
    executor: "browser",
    inputFormats: [],
    outputFormats: [],
    accent: "amber"
  },
  {
    id: "json-formatter",
    nameKey: "tool.jsonFormatter.name",
    descriptionKey: "tool.jsonFormatter.description",
    category: "developer",
    categoryKey: "tool.jsonFormatter.badge",
    route: "json-formatter",
    executor: "browser",
    inputFormats: [".json"],
    outputFormats: [".json"],
    accent: "rose"
  },
  {
    id: "timestamp-converter",
    nameKey: "tool.timestamp.name",
    descriptionKey: "tool.timestamp.description",
    category: "developer",
    categoryKey: "tool.timestamp.badge",
    route: "timestamp-converter",
    executor: "browser",
    inputFormats: [],
    outputFormats: [],
    accent: "cyan"
  },
  {
    id: "ascii-table",
    nameKey: "tool.ascii.name",
    descriptionKey: "tool.ascii.description",
    category: "reference",
    categoryKey: "tool.ascii.badge",
    route: "ascii-table",
    executor: "browser",
    inputFormats: [],
    outputFormats: [],
    accent: "violet"
  },
  {
    id: "base64-codec",
    nameKey: "tool.base64.name",
    descriptionKey: "tool.base64.description",
    category: "developer",
    categoryKey: "tool.base64.badge",
    route: "base64-codec",
    executor: "browser",
    inputFormats: [],
    outputFormats: [],
    accent: "blue"
  }
] as const;

export function getTool(id: string): ToolManifest | undefined {
  return toolRegistry.find((tool) => tool.id === id);
}
