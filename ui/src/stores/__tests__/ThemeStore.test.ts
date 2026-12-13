import { get } from "svelte/store";
import { describe, expect, it, vi } from "vitest";
import { ThemeStore } from "../ThemeStore";
import { FakeMedia } from "./support/FakeMedia";

describe("ThemeStore", () => {
  it("follows the system until the user picks, then persists the pick", async () => {
    const api = {
      getTheme: vi.fn().mockResolvedValue("system"),
      setTheme: vi.fn().mockImplementation(async (t) => t),
    };
    const media = new FakeMedia(true);
    const root = document.createElement("html");
    const store = new ThemeStore(api, media, root);
    await store.load();
    expect(get(store.resolved)).toBe("dark");
    expect(get(store.toggleLabel)).toBe("Light theme");
    media.fire(false);
    expect(root.getAttribute("data-theme")).toBe("light");
    media.fire(true);
    await store.toggle();
    expect(api.setTheme).toHaveBeenCalledWith("light");
    expect(get(store.toggleLabel)).toBe("Dark theme");
    media.fire(true);
    expect(get(store.resolved)).toBe("light");
  });

  it("falls back to the system theme and logs when loading fails", async () => {
    const error = vi.spyOn(console, "error").mockImplementation(() => {});
    const api = {
      getTheme: vi.fn().mockRejectedValue(new Error("boom")),
      setTheme: vi.fn(),
    };
    const root = document.createElement("html");
    const store = new ThemeStore(api, new FakeMedia(false), root);
    await store.load();
    expect(get(store.resolved)).toBe("light");
    expect(error).toHaveBeenCalled();
    error.mockRestore();
  });

  it("keeps the previous theme and logs when saving the toggle fails", async () => {
    const error = vi.spyOn(console, "error").mockImplementation(() => {});
    const api = {
      getTheme: vi.fn().mockResolvedValue("dark"),
      setTheme: vi.fn().mockRejectedValue(new Error("disk full")),
    };
    const store = new ThemeStore(api, new FakeMedia(true), document.createElement("html"));
    await store.load();
    await store.toggle();
    expect(get(store.resolved)).toBe("dark");
    expect(error).toHaveBeenCalled();
    error.mockRestore();
  });

  it("choose stores an explicit choice, including system", async () => {
    const api = {
      getTheme: vi.fn().mockResolvedValue("dark"),
      setTheme: vi.fn().mockImplementation(async (t) => t),
    };
    const store = new ThemeStore(api, new FakeMedia(true), document.createElement("html"));
    await store.load();
    await store.choose("light");
    expect(get(store.choice)).toBe("light");
    await store.choose("system");
    expect(api.setTheme).toHaveBeenLastCalledWith("system");
    expect(get(store.choice)).toBe("system");
  });
});
