import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach, describe, expect, it } from "vitest";
import { IpcRecorder } from "../../test/IpcRecorder";
import { ThemeService } from "../ThemeService";

afterEach(() => clearMocks());

describe("ThemeService", () => {
  it("sends snake_case argument keys", async () => {
    const calls = IpcRecorder.start();
    const theme = new ThemeService();
    await theme.getTheme();
    await theme.setTheme("light");
    expect(calls).toEqual([
      ["get_theme", {}],
      ["set_theme", { theme: "light" }],
    ]);
  });
});
