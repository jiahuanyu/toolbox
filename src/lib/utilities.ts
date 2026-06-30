export function textToHex(value: string): string {
  return [...new TextEncoder().encode(value)]
    .map((byte) => byte.toString(16).padStart(2, "0").toUpperCase())
    .join(" ");
}

export function hexToText(value: string): string {
  const normalized = value
    .replace(/0x/gi, "")
    .replace(/[\s,;:_-]+/g, "");
  if (!normalized) return "";
  if (!/^[0-9a-f]+$/i.test(normalized) || normalized.length % 2 !== 0) {
    throw new Error("INVALID_HEX");
  }
  const bytes = new Uint8Array(normalized.match(/.{2}/g)!.map((part) => Number.parseInt(part, 16)));
  return new TextDecoder("utf-8", { fatal: true }).decode(bytes);
}

export function textToBase64(value: string): string {
  const bytes = new TextEncoder().encode(value);
  let binary = "";
  const chunkSize = 0x8000;
  for (let index = 0; index < bytes.length; index += chunkSize) {
    binary += String.fromCharCode(...bytes.subarray(index, index + chunkSize));
  }
  return btoa(binary);
}

export function base64ToText(value: string): string {
  const normalized = value.replace(/\s+/g, "");
  if (!normalized) return "";
  if (!/^[A-Za-z0-9+/]*={0,2}$/.test(normalized) || normalized.length % 4 !== 0) {
    throw new Error("INVALID_BASE64");
  }
  try {
    const binary = atob(normalized);
    const bytes = Uint8Array.from(binary, (character) => character.charCodeAt(0));
    return new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  } catch {
    throw new Error("INVALID_BASE64");
  }
}

export function parseTimestamp(value: string): Date {
  const trimmed = value.trim();
  if (!/^-?\d{1,16}$/.test(trimmed)) throw new Error("INVALID_TIMESTAMP");
  const numeric = Number(trimmed);
  const milliseconds = Math.abs(numeric) < 100_000_000_000 ? numeric * 1000 : numeric;
  const date = new Date(milliseconds);
  if (Number.isNaN(date.getTime())) throw new Error("INVALID_TIMESTAMP");
  return date;
}

export function toLocalDateTimeValue(date: Date): string {
  const offset = date.getTimezoneOffset() * 60_000;
  return new Date(date.getTime() - offset).toISOString().slice(0, 19);
}

export function localDateTimeToTimestamps(value: string): { seconds: number; milliseconds: number } {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) throw new Error("INVALID_DATE");
  return {
    seconds: Math.floor(date.getTime() / 1000),
    milliseconds: date.getTime()
  };
}

const controlNames = [
  "NUL 空字符", "SOH 标题开始", "STX 正文开始", "ETX 正文结束",
  "EOT 传输结束", "ENQ 请求", "ACK 确认", "BEL 响铃",
  "BS 退格", "HT 水平制表", "LF 换行", "VT 垂直制表",
  "FF 换页", "CR 回车", "SO 移出", "SI 移入",
  "DLE 数据链路转义", "DC1 设备控制 1", "DC2 设备控制 2", "DC3 设备控制 3",
  "DC4 设备控制 4", "NAK 否定确认", "SYN 同步空闲", "ETB 传输块结束",
  "CAN 取消", "EM 介质结束", "SUB 替换", "ESC 转义",
  "FS 文件分隔", "GS 组分隔", "RS 记录分隔", "US 单元分隔"
] as const;

export interface AsciiEntry {
  decimal: number;
  hex: string;
  octal: string;
  binary: string;
  character: string;
  name: string;
}

export const asciiTable: AsciiEntry[] = Array.from({ length: 128 }, (_, decimal) => {
  const printable = decimal >= 32 && decimal <= 126;
  return {
    decimal,
    hex: decimal.toString(16).toUpperCase().padStart(2, "0"),
    octal: decimal.toString(8).padStart(3, "0"),
    binary: decimal.toString(2).padStart(8, "0"),
    character: decimal === 32 ? "空格" : printable ? String.fromCharCode(decimal) : "—",
    name: decimal < 32 ? controlNames[decimal] : decimal === 127 ? "DEL 删除" : ""
  };
});
