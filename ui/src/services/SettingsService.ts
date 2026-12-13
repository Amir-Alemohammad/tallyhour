import { COMMANDS } from "../constants/commands";
import type { SettingsApi } from "../types/api";
import type { PeriodInput } from "../types/generated/PeriodInput";
import type { SalaryPreview } from "../types/generated/SalaryPreview";
import type { SettingsForm } from "../types/generated/SettingsForm";
import type { SettingsSaveResult } from "../types/generated/SettingsSaveResult";
import { TauriBridge } from "./TauriBridge";

export class SettingsService implements SettingsApi {
  getSettings(): Promise<SettingsForm> {
    return TauriBridge.invoke(COMMANDS.getSettings);
  }
  saveSettings(form: SettingsForm): Promise<SettingsSaveResult> {
    return TauriBridge.invoke(COMMANDS.saveSettings, { form });
  }
  salaryPreview(period: PeriodInput | null): Promise<SalaryPreview> {
    return TauriBridge.invoke(COMMANDS.salaryPreview, { period });
  }
  databasePath(): Promise<string> {
    return TauriBridge.invoke(COMMANDS.getDatabasePath);
  }
}
