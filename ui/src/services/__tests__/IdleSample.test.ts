import { describe, expect, it } from "vitest";
import { FakeTrackerApi } from "../../stores/__tests__/support/FakeTrackerApi";
import { IdleSample } from "../IdleSample";

describe("IdleSample", () => {
  it("builds the mockup's 12-minute sample on the running project", () => {
    const now = new Date(2026, 11, 9, 14, 32).getTime();
    expect(
      IdleSample.preview(
        now,
        FakeTrackerApi.view({ id: 3, project_name: "Platform API", start_utc_ms: now - 3_600_000 }),
      ),
    ).toEqual({
      prompt_id: 0,
      entry_id: 3,
      entry_start_ms: now - 3_600_000,
      away_minutes: 12,
      away_label: "12 min",
      since_label: "14:20",
      project_name: "Platform API",
    });
    expect(IdleSample.preview(now, null).project_name).toBe("your last project");
  });
});
