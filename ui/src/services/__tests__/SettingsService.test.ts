import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach, describe, expect, it } from "vitest";
import { IpcRecorder } from "../../test/IpcRecorder";
import type { SettingsForm } from "../../types/generated/SettingsForm";
import { SettingsService } from "../SettingsService";

afterEach(() => clearMocks());

const nov = { start: "2026-11-01", end: "2026-11-30" };

describe("SettingsService", () => {
  it("sends snake_case keys", async () => {
    const calls = IpcRecorder.start();
    const s = new SettingsService();
    const form = { marker: true } as unknown as SettingsForm;
    await s.getSettings();
    await s.saveSettings(form);
    await s.salaryPreview(null);
    await s.salaryPreview(nov);
    await s.databasePath();
    expect(calls).toEqual([
      ["get_settings", {}],
      ["save_settings", { form }],
      ["salary_preview", { period: null }],
      ["salary_preview", { period: nov }],
      ["get_database_path", {}],
    ]);
  });
});
