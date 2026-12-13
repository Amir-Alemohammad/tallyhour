import { get } from "svelte/store";
import { beforeEach, describe, expect, it, vi, type Mock } from "vitest";
import { ProjectsStore } from "../ProjectsStore";
import { ToastStore } from "../ToastStore";
import type { ProjectInput } from "../../types/generated/ProjectInput";
import { FakeProjectsApi } from "./support/FakeProjectsApi";

describe("ProjectsStore", () => {
  const input: ProjectInput = {
    name: "Ops",
    color: "#2BB3A3",
    billable_default: true,
    estimate_hours: "0",
  };
  const row = FakeProjectsApi.row();
  let api: FakeProjectsApi;
  let toasts: ToastStore;
  let onchange: Mock<() => void>;
  let store: ProjectsStore;

  beforeEach(() => {
    api = new FakeProjectsApi();
    toasts = new ToastStore();
    onchange = vi.fn();
    store = new ProjectsStore(api, toasts, onchange);
  });

  it("load fetches active projects; the switch refetches with archived", async () => {
    await store.load();
    expect(api.getPage).toHaveBeenLastCalledWith(false);
    expect(get(store.page).rows).toHaveLength(1);
    await store.setShowArchived(true);
    expect(api.getPage).toHaveBeenLastCalledWith(true);
    expect(get(store.showArchived)).toBe(true);
  });

  it("ignores a stale page that answers after a newer request", async () => {
    const stale = FakeProjectsApi.page([]);
    let answerStale: (page: typeof stale) => void = () => undefined;
    api.getPage.mockImplementationOnce(() => new Promise((resolve) => (answerStale = resolve)));
    const first = store.setShowArchived(true);
    await store.setShowArchived(false);
    answerStale(stale);
    await first;
    expect(get(store.page).rows).toHaveLength(1);
  });

  it("starts empty", () => {
    expect(get(store.page)).toEqual({ rows: [], palette: [], next_color: "" });
    expect(get(store.showArchived)).toBe(false);
  });

  it("save adds, toasts, reloads and notifies", async () => {
    expect(await store.save(null, input)).toEqual({ kind: "saved" });
    expect(api.add).toHaveBeenCalledWith(input);
    expect(get(toasts.current)?.text).toBe("Project created");
    expect(onchange).toHaveBeenCalledTimes(1);
    expect(api.getPage).toHaveBeenCalledTimes(1);
    expect(await store.save(4, input)).toEqual({ kind: "saved" });
    expect(api.edit).toHaveBeenCalledWith(4, input);
    expect(get(toasts.current)?.text).toBe("Project saved");
  });

  it("save returns a duplicate-name message for the dialog without a toast", async () => {
    api.add.mockRejectedValueOnce({
      code: "duplicate_name",
      message: "The name “Ops” is already taken",
    });
    expect(await store.save(null, input)).toEqual({
      kind: "inline",
      message: "The name “Ops” is already taken",
    });
    expect(get(toasts.current)).toBeNull();
    expect(onchange).not.toHaveBeenCalled();
  });

  it("save returns inline for invalid input", async () => {
    api.edit.mockRejectedValueOnce({ code: "invalid_input", message: "Pick a color" });
    expect(await store.save(4, input)).toEqual({ kind: "inline", message: "Pick a color" });
  });

  it("another save failure toasts and reports failed", async () => {
    api.add.mockRejectedValueOnce({ code: "database", message: "boom" });
    vi.spyOn(console, "error").mockImplementation(() => undefined);
    expect(await store.save(null, input)).toEqual({ kind: "failed" });
    expect(get(toasts.current)?.text).toBe("Something went wrong. Try again.");
    expect(onchange).not.toHaveBeenCalled();
  });

  it("a refused delete toasts the store's reason and keeps the row", async () => {
    api.remove.mockRejectedValueOnce({
      code: "project_has_entries",
      message: "It has time entries. Archive it instead.",
    });
    await store.remove(row);
    expect(get(toasts.current)?.text).toBe("It has time entries. Archive it instead.");
    expect(api.getPage).not.toHaveBeenCalled();
    expect(onchange).not.toHaveBeenCalled();
  });

  it("delete toasts, reloads and notifies", async () => {
    await store.remove(row);
    expect(api.remove).toHaveBeenCalledWith(row.id);
    expect(get(toasts.current)?.text).toBe("Project deleted");
    expect(api.getPage).toHaveBeenCalledTimes(1);
    expect(onchange).toHaveBeenCalledTimes(1);
  });

  it("archive and restore toast and notify", async () => {
    await store.toggleArchived({ ...row, archived: false });
    expect(api.setArchived).toHaveBeenCalledWith(row.id, true);
    expect(get(toasts.current)?.text).toBe("Project archived");
    await store.toggleArchived({ ...row, archived: true });
    expect(api.setArchived).toHaveBeenLastCalledWith(row.id, false);
    expect(get(toasts.current)?.text).toBe("Project restored");
    expect(onchange).toHaveBeenCalledTimes(2);
  });
});
