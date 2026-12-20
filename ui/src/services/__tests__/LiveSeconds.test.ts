import { describe, expect, it } from "vitest";
import { LiveSeconds } from "../LiveSeconds";

describe("LiveSeconds", () => {
  it("floors to whole seconds and never goes negative", () => {
    expect(LiveSeconds.since(0, 999)).toBe(0);
    expect(LiveSeconds.since(0, 1_000)).toBe(1);
    expect(LiveSeconds.since(0, 84_999)).toBe(84);
    expect(LiveSeconds.since(5_000, 0)).toBe(0);
  });
});
