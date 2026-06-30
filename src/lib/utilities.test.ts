import { describe, expect, it } from "vitest";
import { asciiTable, hexToText, parseTimestamp, textToHex } from "./utilities";

describe("local utility conversions", () => {
  it("round trips UTF-8 text and hex", () => {
    const source = "你好, Toolbox!";
    expect(hexToText(textToHex(source))).toBe(source);
  });

  it("rejects malformed hex", () => {
    expect(() => hexToText("ABC")).toThrow();
    expect(() => hexToText("GG")).toThrow();
  });

  it("accepts seconds and milliseconds timestamps", () => {
    expect(parseTimestamp("1700000000").getTime()).toBe(1_700_000_000_000);
    expect(parseTimestamp("1700000000000").getTime()).toBe(1_700_000_000_000);
  });

  it("contains all standard ASCII entries", () => {
    expect(asciiTable).toHaveLength(128);
    expect(asciiTable[65].character).toBe("A");
  });
});
