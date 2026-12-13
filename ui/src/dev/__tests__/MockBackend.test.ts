import { describe, expect, it } from "vitest";
import type { EntryView } from "../../types/generated/EntryView";
import type { RecentEntries } from "../../types/generated/RecentEntries";
import { MockBackend } from "../MockBackend";

describe("MockBackend", () => {
  it("serves the tracker commands consistently", () => {
    const b = new MockBackend(() => new Date(2026, 11, 11, 10, 24).getTime());
    expect((b.handle("get_running", {}) as EntryView).description).toBe(
      "Export spec for salary report",
    );
    const stopped = b.handle("stop_timer", {}) as EntryView;
    expect(stopped.duration_label).toBe("1:24");
    const recent = b.handle("list_recent", { days: 14 }) as RecentEntries;
    expect(recent.days[0].label.startsWith("Today · ")).toBe(true);
  });
});
