import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { afterEach, describe, expect, it } from "vitest";
import { TauriBridge } from "../TauriBridge";

afterEach(() => clearMocks());

describe("TauriBridge", () => {
  it("resolves with the command result", async () => {
    mockIPC(() => 42);
    await expect(TauriBridge.invoke<number>("week_total")).resolves.toBe(42);
  });

  it("passes an AppErrorPayload through", async () => {
    const payload = { code: "invalid_input", message: "that time does not exist on this date" };
    mockIPC(() => {
      throw payload;
    });
    await expect(TauriBridge.invoke("create_entry")).rejects.toEqual(payload);
  });

  it("wraps anything else as an internal error", async () => {
    mockIPC(() => {
      throw new Error("kaput");
    });
    await expect(TauriBridge.invoke("get_running")).rejects.toEqual({
      code: "internal",
      message: "kaput",
    });
    expect(TauriBridge.toPayload("boom")).toEqual({ code: "internal", message: "boom" });
    expect(TauriBridge.toPayload({ code: 1 })).toMatchObject({ code: "internal" });
    expect(TauriBridge.toPayload(null)).toMatchObject({ code: "internal" });
  });
});
