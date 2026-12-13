import { describe, expect, it } from "vitest";
import { ThemeController } from "../ThemeController";

describe("ThemeController", () => {
  it("resolves the theme", () => {
    expect(ThemeController.resolve("system", true)).toBe("dark");
    expect(ThemeController.resolve("system", false)).toBe("light");
    expect(ThemeController.resolve("dark", false)).toBe("dark");
    expect(ThemeController.resolve("light", true)).toBe("light");
  });

  it("always sets the attribute on the root", () => {
    const root = document.createElement("html");
    ThemeController.apply(root, "dark");
    expect(root.getAttribute("data-theme")).toBe("dark");
    ThemeController.apply(root, "light");
    expect(root.getAttribute("data-theme")).toBe("light");
  });
});
