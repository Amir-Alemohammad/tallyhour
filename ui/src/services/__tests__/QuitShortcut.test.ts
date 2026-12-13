import { describe, expect, it } from "vitest";
import { QuitShortcut } from "../QuitShortcut";

describe("QuitShortcut", () => {
  it.each([
    [{ key: "q", ctrlKey: true }, true],
    [{ key: "Q", metaKey: true }, true],
    [{ key: "q", ctrlKey: true, shiftKey: true }, false],
    [{ key: "q", ctrlKey: true, altKey: true }, false],
    [{ key: "q" }, false],
    [{ key: "w", ctrlKey: true }, false],
  ])("%o -> %s", (event, expected) => {
    const keys = { ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, ...event };
    expect(QuitShortcut.matches(keys)).toBe(expected);
  });
});
