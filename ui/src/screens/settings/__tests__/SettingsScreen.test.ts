import { FakeBackupApi } from "../../../stores/__tests__/support/FakeBackupApi";
import { FakeImportApi } from "../../../stores/__tests__/support/FakeImportApi";
import { FakeMedia } from "../../../stores/__tests__/support/FakeMedia";
import { FakeMonthOverrideApi } from "../../../stores/__tests__/support/FakeMonthOverrideApi";
import { FakeSettingsApi } from "../../../stores/__tests__/support/FakeSettingsApi";
import { BackupStore } from "../../../stores/BackupStore";
import { ImportStore } from "../../../stores/ImportStore";
import { MonthOverrideStore } from "../../../stores/MonthOverrideStore";
import { SettingsStore } from "../../../stores/SettingsStore";
import { ZoneStore } from "../../../stores/ZoneStore";
import { FakeZoneApi } from "../../../stores/__tests__/support/FakeZoneApi";
import { ThemeStore } from "../../../stores/ThemeStore";
import { ToastStore } from "../../../stores/ToastStore";
import { user } from "../../../test/user";
import type { ThemeApi } from "../../../types/api";
import SettingsScreen from "../SettingsScreen.svelte";
import { render } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi, type Mock } from "vitest";

describe("SettingsScreen", () => {
  let api: FakeSettingsApi;
  let themeApi: { [K in keyof ThemeApi]: Mock<ThemeApi[K]> };
  let onpreviewidle: Mock<() => void>;
  let importApi: FakeImportApi;
  let backupApi: FakeBackupApi;

  function mount() {
    const toasts = new ToastStore();
    const settings = new SettingsStore(api, toasts);
    const overrides = new MonthOverrideStore(new FakeMonthOverrideApi(), toasts, () => undefined);
    const theme = new ThemeStore(themeApi, new FakeMedia(true), document.createElement("html"));
    const zone = new ZoneStore(new FakeZoneApi(), toasts);
    const imports = new ImportStore(importApi, toasts, () => undefined);
    const backups = new BackupStore(backupApi, toasts, () => undefined);
    return render(SettingsScreen, {
      settings,
      overrides,
      theme,
      zone,
      onpreviewidle,
      imports,
      backups,
    });
  }

  beforeEach(() => {
    onpreviewidle = vi.fn<() => void>();
    api = new FakeSettingsApi();
    importApi = new FakeImportApi();
    backupApi = new FakeBackupApi();
    api.getSettings.mockResolvedValue(
      FakeSettingsApi.form({ required_hours: "145", reminder_time: "09:30" }),
    );
    api.salaryPreview.mockResolvedValue({
      ...FakeSettingsApi.preview(),
      period_label: "Nov 1 – Nov 30, 2026",
      overtime_hours: "5:45",
      overtime_factor: "1×",
      total: "$2,703.10",
    });
    themeApi = {
      getTheme: vi.fn<ThemeApi["getTheme"]>().mockResolvedValue("system"),
      setTheme: vi.fn<ThemeApi["setTheme"]>().mockImplementation(async (choice) => choice),
    };
  });

  it("renders pay, preview and data", async () => {
    const { findByLabelText, getByText } = mount();
    expect(await findByLabelText("Monthly salary (USD)")).toHaveValue("2600");
    expect(getByText("Preview · Nov 1 – Nov 30, 2026")).toBeInTheDocument();
    expect(getByText("$2,703.10")).toBeInTheDocument();
    expect(getByText("Overtime 5:45 × 1×")).toBeInTheDocument();
    expect(getByText("/data/tallyhour.db")).toBeInTheDocument();
  });

  it("the data buttons are live", async () => {
    const { findByLabelText, getByRole, getByText } = mount();
    await findByLabelText("Monthly salary (USD)");
    await user.click(getByRole("button", { name: "Back up (JSON)" }));
    expect(backupApi.save).toHaveBeenCalled();
    await user.click(getByRole("button", { name: "Import from Clockify (CSV)…" }));
    expect(importApi.pick).toHaveBeenCalled();
    expect(
      getByText(
        "Import reads Clockify's Detailed report CSV and creates missing projects and tags.",
      ),
    ).toBeInTheDocument();
  });

  it("Restore opens the restore dialog", async () => {
    const { findByLabelText, getByRole, findByRole } = mount();
    await findByLabelText("Monthly salary (USD)");
    await user.click(getByRole("button", { name: "Restore from backup (JSON)…" }));
    expect(backupApi.pickRestore).toHaveBeenCalled();
    expect(await findByRole("dialog", { name: "Restore from backup" })).toBeInTheDocument();
  });

  it("segmented and switch changes save the one field", async () => {
    const { findByLabelText, getByRole, getByLabelText, queryByRole } = mount();
    await findByLabelText("Monthly salary (USD)");
    await user.click(getByRole("button", { name: "Hourly rate" }));
    expect(api.saveSettings).toHaveBeenLastCalledWith(
      expect.objectContaining({ pay_mode: "hourly" }),
    );
    expect(getByLabelText("Hourly rate (USD)")).toBeInTheDocument();
    expect(queryByRole("switch", { name: /Deduct missing hours/ })).toBeNull();
    await user.click(getByRole("button", { name: "IRT (Toman)" }));
    expect(api.saveSettings).toHaveBeenLastCalledWith(
      expect.objectContaining({ currency: "IRT", amount: "2600" }),
    );
  });

  it("a refused value shows its message under the field", async () => {
    api.saveSettings.mockResolvedValueOnce({
      form: FakeSettingsApi.form(),
      error: { field: "required_hours", message: "Enter whole hours from 1 to 744" },
    });
    const { findByLabelText, findByText, getByLabelText } = mount();
    const field = await findByLabelText("Required hours per month");
    await user.clear(field);
    await user.type(field, "0");
    await user.tab();
    expect(await findByText("Enter whole hours from 1 to 744")).toBeInTheDocument();
    expect(getByLabelText("Required hours per month")).toHaveValue("0");
  });

  it("keeps a refused amount as typed with its message after tabbing away", async () => {
    const { findByLabelText, findByText, getByLabelText } = mount();
    const field = await findByLabelText("Monthly salary (USD)");
    await user.clear(field);
    await user.type(field, "2,600");
    await user.tab();
    expect(await findByText("Enter a number like 2600 or 18.50")).toBeInTheDocument();
    expect(getByLabelText("Monthly salary (USD)")).toHaveValue("2,600");
  });

  it("tracking labels carry the stored values", async () => {
    const { findByRole, getByRole } = mount();
    expect(
      await findByRole("switch", { name: "Ask about idle time after 10 min away" }),
    ).toBeChecked();
    expect(
      getByRole("switch", { name: "Remind me to start at 09:30 on workdays" }),
    ).toBeInTheDocument();
  });

  it("tracking labels keep the stored value while a refused one is typed", async () => {
    const { findByLabelText, getByRole } = mount();
    const field = await findByLabelText("Idle minutes");
    await user.clear(field);
    await user.type(field, "0");
    await user.tab();
    expect(field).toHaveValue("0");
    expect(
      getByRole("switch", { name: "Ask about idle time after 10 min away" }),
    ).toBeInTheDocument();
  });

  it("theme choice uses the theme store", async () => {
    const { findByLabelText, getByRole } = mount();
    await findByLabelText("Monthly salary (USD)");
    await user.click(getByRole("button", { name: "Light" }));
    expect(themeApi.setTheme).toHaveBeenCalledWith("light");
  });

  it("offers a retry when the settings fail to load", async () => {
    vi.spyOn(console, "error").mockImplementation(() => undefined);
    api.getSettings.mockRejectedValueOnce({ code: "database", message: "x" });
    const { findByRole, findByLabelText } = mount();
    await user.click(await findByRole("button", { name: "Retry" }));
    expect(await findByLabelText("Monthly salary (USD)")).toBeInTheDocument();
  });

  it("the preview button opens the sample prompt", async () => {
    const { findByRole } = mount();
    await user.click(await findByRole("button", { name: "Preview the idle prompt" }));
    expect(onpreviewidle).toHaveBeenCalledTimes(1);
  });
});
