export type OcrMode = "auto" | "always" | "never";
export type OcrLanguage = "chi_sim" | "eng";
export type ToolId =
  | "pdf-to-word"
  | "pdf-to-markdown"
  | "image-to-text"
  | "hex-to-text"
  | "text-to-hex"
  | "json-formatter"
  | "timestamp-converter"
  | "ascii-table"
  | "base64-codec";

export type JobStatus =
  | "queued"
  | "analyzing"
  | "converting"
  | "ocr"
  | "writing"
  | "completed"
  | "failed"
  | "cancelled";

export interface PdfConversionRequest {
  inputPaths: string[];
  outputDirectory: string;
  overwrite: boolean;
  ocrMode: OcrMode;
  ocrLanguages: OcrLanguage[];
  password?: string;
  embedImages?: boolean;
}

export interface JobError {
  code: string;
  message: string;
}

export interface JobSnapshot {
  id: string;
  toolId: ToolId;
  inputPath: string;
  outputPath?: string;
  status: JobStatus;
  stage?: string;
  progress: number;
  error?: JobError;
  createdAt: string;
  updatedAt: string;
}

export type ToolCategory = "document" | "image" | "developer" | "reference";

export interface ToolManifest {
  id: ToolId;
  nameKey: string;
  descriptionKey: string;
  category: ToolCategory;
  categoryKey: string;
  route: string;
  executor: string;
  inputFormats: string[];
  outputFormats: string[];
  accent: "violet" | "emerald" | "blue" | "amber" | "rose" | "cyan";
}

export interface AppSettings {
  outputDirectory: string;
  ocrMode: OcrMode;
  ocrLanguages: OcrLanguage[];
  openAfterComplete: boolean;
  theme: "light" | "dark" | "system";
}
