import { get } from "svelte/store";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { MESSAGES } from "../../constants/messages";
import { IdleStore } from "../IdleStore";
import { ToastStore } from "../ToastStore";
import { FakeIdleApi } from "./support/FakeIdleApi";
import { FakeTrackerApi } from "./support/FakeTrackerApi";

describe("IdleStore", () => {
  let api: FakeIdleApi;
  let toasts: ToastStore;
  let onresolved: ReturnType<typeof vi.fn<() => void>>;
  let store: IdleStore;

  beforeEach(() => {
    api = new FakeIdleApi();
    toasts = new ToastStore();
    onresolved = vi.fn<() => void>();
    store = new IdleStore(api, toasts, onresolved);
  });

  it("loads a pending prompt", async () => {
    api.pending.mockResolvedValue(FakeIdleApi.prompt());
    await store.load();
    expect(get(store.prompt)?.away_label).toBe("12 min");
  });

  it("load with nothing pending shows no prompt", async () => {
    await store.load();
    expect(get(store.prompt)).toBeNull();
  });

  it("a failed load is toasted and shows no prompt", async () => {
    api.pending.mockRejectedValue({ code: "invalid_input", message: "No idle source" });
    await store.load();
    expect(get(toasts.current)?.text).toBe("No idle source");
    expect(get(store.prompt)).toBeNull();
  });

  it.each([
    ["keep", FakeTrackerApi.view(), null],
    ["trim", FakeTrackerApi.view(), "Removed 12 min of idle time"],
    [
      "stop",
      FakeTrackerApi.view({ duration_label: "1:00", project_name: "Platform API" }),
      "Saved 1:00 on Platform API",
    ],
    ["stop", null, "Running entry discarded"],
  ] as const)("%s resolves, toasts and reloads", async (choice, answer, toast) => {
    store.show(FakeIdleApi.prompt({ prompt_id: 7 }));
    api.resolve.mockResolvedValue(answer);
    await store.resolve(choice);
    expect(api.resolve).toHaveBeenCalledWith(7, choice);
    expect(get(store.prompt)).toBeNull();
    expect(get(toasts.current)?.text ?? null).toBe(toast);
    expect(onresolved).toHaveBeenCalledTimes(1);
  });

  it("closes the dialog before the backend answers", async () => {
    store.show(FakeIdleApi.prompt());
    let finish: (value: null) => void = () => {};
    api.resolve.mockReturnValue(new Promise((done) => (finish = done)));
    const pending = store.resolve("keep");
    expect(get(store.prompt)).toBeNull();
    finish(null);
    await pending;
  });

  it("a second resolve while the first is in flight does not call the backend again", async () => {
    store.show(FakeIdleApi.prompt());
    let finish: (value: null) => void = () => {};
    api.resolve.mockReturnValue(new Promise((done) => (finish = done)));
    const first = store.resolve("stop");
    await store.resolve("trim");
    finish(null);
    await first;
    expect(api.resolve).toHaveBeenCalledTimes(1);
    expect(onresolved).toHaveBeenCalledTimes(1);
  });

  it("a stale answer toasts the refusal and still reloads", async () => {
    store.show(FakeIdleApi.prompt());
    api.resolve.mockRejectedValue({
      code: "invalid_input",
      message: "The timer changed since you were away, so nothing was removed",
    });
    await store.resolve("trim");
    expect(get(toasts.current)?.text).toBe(
      "The timer changed since you were away, so nothing was removed",
    );
    expect(onresolved).toHaveBeenCalledTimes(1);
    expect(get(store.prompt)).toBeNull(); // the backend cleared it: nothing pending
  });

  it("a failed answer toasts and shows the pending prompt again", async () => {
    const prompt = FakeIdleApi.prompt();
    vi.spyOn(console, "error").mockImplementation(() => {});
    store.show(prompt);
    api.resolve.mockRejectedValue({ code: "database", message: "disk I/O error" });
    api.pending.mockResolvedValue(prompt);
    await store.resolve("trim");
    expect(get(toasts.current)?.text).toBe(MESSAGES.somethingWrong);
    expect(get(store.prompt)).toEqual(prompt);
    expect(onresolved).toHaveBeenCalledTimes(1);
  });

  it("load closes a dialog whose prompt is no longer pending", async () => {
    store.show(FakeIdleApi.prompt());
    await store.load();
    expect(get(store.prompt)).toBeNull();
  });

  it("load replaces a dialog that shows another prompt", async () => {
    store.show(FakeIdleApi.prompt({ prompt_id: 1 }));
    api.pending.mockResolvedValue(FakeIdleApi.prompt({ prompt_id: 2, away_label: "40 min" }));
    await store.load();
    expect(get(store.prompt)?.away_label).toBe("40 min");
  });

  it("load leaves a preview and a dialog it cannot check alone", async () => {
    store.preview(FakeIdleApi.prompt({ prompt_id: 0 }));
    await store.load();
    expect(get(store.prompt)?.prompt_id).toBe(0);
    store.show(FakeIdleApi.prompt());
    api.pending.mockRejectedValue({ code: "invalid_input", message: "No idle source" });
    await store.load();
    expect(get(store.prompt)?.prompt_id).toBe(1);
  });

  it("a load begun before a newer prompt was shown does not close it", async () => {
    let readPending: (value: null) => void = () => {};
    api.pending.mockReturnValueOnce(new Promise((done) => (readPending = done)));
    const before = store.load();
    store.show(FakeIdleApi.prompt({ prompt_id: 2 }));
    readPending(null);
    await before;
    expect(get(store.prompt)?.prompt_id).toBe(2);
  });

  it("a load that overlaps an answer does not reopen the answered prompt", async () => {
    const prompt = FakeIdleApi.prompt();
    store.show(prompt);
    let readPending: (value: typeof prompt) => void = () => {};
    api.pending.mockReturnValueOnce(new Promise((done) => (readPending = done)));
    const before = store.load(); // read before the answer, returned after it
    let finish: (value: null) => void = () => {};
    api.resolve.mockReturnValue(new Promise((done) => (finish = done)));
    const answer = store.resolve("keep");
    api.pending.mockResolvedValueOnce(prompt);
    await store.load(); // read while the answer is in flight
    expect(get(store.prompt)).toBeNull();
    finish(null);
    await answer;
    readPending(prompt);
    await before;
    expect(get(store.prompt)).toBeNull();
  });

  it("a preview closes without calling the backend", async () => {
    store.preview(FakeIdleApi.prompt());
    await store.resolve("stop");
    expect(api.resolve).not.toHaveBeenCalled();
    expect(onresolved).not.toHaveBeenCalled();
    expect(get(store.prompt)).toBeNull();
    expect(get(toasts.current)).toBeNull();
  });

  it("resolving with no prompt open does nothing", async () => {
    await store.resolve("keep");
    expect(api.resolve).not.toHaveBeenCalled();
    expect(onresolved).not.toHaveBeenCalled();
  });
});
