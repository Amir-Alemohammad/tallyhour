import { get } from "svelte/store";
import { beforeEach, describe, expect, it } from "vitest";
import { DEFAULT_EXPORT_OPTIONS } from "../../constants/export";
import { EMPTY_FILTER } from "../../constants/reports";
import { ExportFixture } from "../../test/ExportFixture";
import type { ExportPreview } from "../../types/generated/ExportPreview";
import type { ReportScope } from "../../types/reports";
import { ExportStore } from "../ExportStore";
import { ToastStore } from "../ToastStore";
import { FakeExportApi } from "./support/FakeExportApi";

describe("ExportStore", () => {
  const scope: ReportScope = {
    period: { start: "2026-11-01", end: "2026-11-30" },
    filter: EMPTY_FILTER,
    group_by: "project",
  };
  const savedName = "tallyhour-salary-statement-2026-11-01_2026-11-30.pdf";
  let api: FakeExportApi;
  let toasts: ToastStore;
  let store: ExportStore;

  beforeEach(() => {
    api = new FakeExportApi();
    toasts = new ToastStore();
    store = new ExportStore(api, () => scope, toasts);
  });

  it("opens with the Reports scope and the default choices", async () => {
    await store.show();
    expect(get(store.open)).toBe(true);
    expect(api.preview).toHaveBeenLastCalledWith({
      ...scope,
      format: "pdf",
      kind: "salary",
      options: DEFAULT_EXPORT_OPTIONS,
    });
    expect(get(store.preview)?.file_name).toBe(savedName);
  });

  it("does not open before Reports has a period", async () => {
    const early = new ExportStore(api, () => null, toasts);
    await early.show();
    expect(get(early.open)).toBe(false);
    expect(api.preview).not.toHaveBeenCalled();
  });

  it("each choice refetches and the last answer wins", async () => {
    await store.show();
    let releaseSlow!: (v: ExportPreview) => void;
    api.preview.mockImplementationOnce(() => new Promise((r) => (releaseSlow = r)));
    const slow = store.setFormat("csv");
    api.preview.mockResolvedValueOnce(ExportFixture.preview({ file_name: "new.json" }));
    await store.setFormat("json");
    releaseSlow(ExportFixture.preview({ file_name: "old.csv" }));
    await slow;
    expect(get(store.preview)?.file_name).toBe("new.json");
    await store.toggle("entries");
    expect(api.preview).toHaveBeenLastCalledWith(
      expect.objectContaining({
        format: "json",
        options: { ...DEFAULT_EXPORT_OPTIONS, entries: true },
      }),
    );
  });

  it("saving toasts the file and closes; a cancelled dialog does nothing", async () => {
    await store.show();
    await store.save();
    expect(get(toasts.current)?.text).toBe(`Saved ${savedName}`);
    expect(get(store.open)).toBe(false);
    api.save.mockResolvedValueOnce(null);
    toasts.dismiss();
    await store.show();
    await store.save();
    expect(get(store.open)).toBe(true);
    expect(get(toasts.current)).toBeNull();
  });

  it("a failed save shows the error and keeps the dialog open", async () => {
    api.save.mockRejectedValueOnce({ code: "invalid_input", message: "Pick a valid period" });
    await store.show();
    await store.save();
    expect(get(toasts.current)?.text).toBe("Pick a valid period");
    expect([get(store.open), get(store.saving)]).toEqual([true, false]);
  });

  it("keeps choices between openings", async () => {
    await store.show();
    await store.setKind("weekly");
    store.hide();
    await store.show();
    expect(api.preview).toHaveBeenLastCalledWith(expect.objectContaining({ kind: "weekly" }));
  });
});
