import { describe, expect, it } from "vitest";
import { LiveMinutes } from "../LiveMinutes";

describe("LiveMinutes", () => {
  it("rounds half up and never goes negative", () => {
    expect(LiveMinutes.since(0, 29_999)).toBe(0);
    expect(LiveMinutes.since(0, 30_000)).toBe(1);
    expect(LiveMinutes.since(60_000, 0)).toBe(0);
  });
});
