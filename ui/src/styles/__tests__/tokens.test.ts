import { describe, expect, it } from "vitest";
import tokens from "../tokens.css?raw";

describe("tokens.css", () => {
  it("defines every mockup token for dark and light", () => {
    const [dark, light] = tokens.split(':root[data-theme="light"]');
    for (const name of [
      "--bg",
      "--panel",
      "--raise",
      "--line",
      "--text",
      "--muted",
      "--accent",
      "--accentInk",
      "--soft",
      "--ok",
      "--okSoft",
      "--warn",
      "--danger",
    ]) {
      expect(dark).toContain(`${name}:`);
      expect(light).toContain(`${name}:`);
    }
    expect(dark).toContain("--accent:#6A8AFF");
    expect(dark).toContain("--soft:rgba(66,107,255,.10)");
    expect(light).toContain("--accent:#3651D4");
  });
});
