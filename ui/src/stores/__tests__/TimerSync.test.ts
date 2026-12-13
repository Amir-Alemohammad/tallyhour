import { describe, expect, it, vi } from "vitest";
import { TimerSync } from "../TimerSync";

describe("TimerSync", () => {
  it("reloads the tracker, then the views", async () => {
    const tracker = { load: vi.fn<() => Promise<void>>().mockResolvedValue(undefined) };
    const views = { reload: vi.fn<() => void>() };
    await new TimerSync(tracker, views).refresh();
    expect(tracker.load).toHaveBeenCalledTimes(1);
    expect(views.reload).toHaveBeenCalledTimes(1);
    expect(tracker.load.mock.invocationCallOrder[0]).toBeLessThan(
      views.reload.mock.invocationCallOrder[0],
    );
  });

  it("does not reload the views before the tracker has loaded", async () => {
    let finish: () => void = () => {};
    const tracker = { load: vi.fn(() => new Promise<void>((done) => (finish = done))) };
    const views = { reload: vi.fn<() => void>() };
    const refreshing = new TimerSync(tracker, views).refresh();
    expect(views.reload).not.toHaveBeenCalled();
    finish();
    await refreshing;
    expect(views.reload).toHaveBeenCalledTimes(1);
  });
});
