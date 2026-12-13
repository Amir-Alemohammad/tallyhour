import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach, describe, expect, it } from "vitest";
import { IpcRecorder } from "../../test/IpcRecorder";
import { MonthOverrideService } from "../MonthOverrideService";

afterEach(() => clearMocks());

describe("MonthOverrideService", () => {
  it("sends snake_case keys", async () => {
    const calls = IpcRecorder.start();
    const s = new MonthOverrideService();
    await s.list();
    await s.set("2026-11", "160");
    await s.remove("2026-11");
    expect(calls).toEqual([
      ["list_month_overrides", {}],
      ["set_month_override", { year_month: "2026-11", hours: "160" }],
      ["remove_month_override", { year_month: "2026-11" }],
    ]);
  });
});
