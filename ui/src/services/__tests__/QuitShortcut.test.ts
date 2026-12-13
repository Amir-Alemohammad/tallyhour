import { describe, expect, it } from "vitest";
import { QuitShortcut } from "../QuitShortcut";

describe("QuitShortcut", () => {
  it.each([
    [{ key: "q", code: "KeyQ", ctrlKey: true }, true],
    [{ key: "Q", code: "KeyQ", metaKey: true }, true],
    [{ key: "ض", code: "KeyQ", ctrlKey: true }, true],
    [{ key: "q", code: "KeyQ", ctrlKey: true, shiftKey: true }, false],
    [{ key: "q", code: "KeyQ", ctrlKey: true, altKey: true }, false],
    [{ key: "q", code: "KeyQ" }, false],
    [{ key: "w", code: "KeyW", ctrlKey: true }, false],
    [{ key: "a", code: "KeyQ", ctrlKey: true }, false],
    [{ key: "q", code: "KeyA", ctrlKey: true }, true],
    [{ key: "q", code: "KeyX", ctrlKey: true }, true],
    [{ key: "q", code: "KeyW", ctrlKey: true }, true],
  ])("%o -> %s", (event, expected) => {
    const keys = { ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, ...event };
    expect(QuitShortcut.matches(keys)).toBe(expected);
  });
});
