import assert from "node:assert/strict";
import test, { after } from "node:test";
import { BundleConfigChecker } from "../bundle/BundleConfigChecker.mjs";
import { DESKTOP_LINES, ICON_FILES } from "../constants/bundle.mjs";
import { BundleFixture } from "./support/BundleFixture.mjs";

after(() => BundleFixture.cleanup());

test("a valid bundle passes", () => {
  assert.deepEqual(new BundleConfigChecker(new BundleFixture().build()).run(), []);
});

test("wrong product name", () => {
  const dir = new BundleFixture().withConfig((c) => (c.productName = "Other")).build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), ["productName must be Tallyhour"]);
});

test("wrong identifier", () => {
  const dir = new BundleFixture().withConfig((c) => (c.identifier = "com.example.app")).build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), [
    "identifier must be app.tallyhour.Tallyhour",
  ]);
});

test("wrong targets", () => {
  const dir = new BundleFixture().withConfig((c) => (c.bundle.targets = ["deb"])).build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), [
    'bundle.targets must be ["deb","appimage","dmg"]',
  ]);
});

test("missing appindicator depend", () => {
  const dir = new BundleFixture()
    .withConfig((c) => (c.bundle.linux.deb.depends = ["libwebkit2gtk-4.1-0"]))
    .build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), [
    "bundle.linux.deb.depends is missing libayatana-appindicator3-1",
  ]);
});

test("unexpected depend", () => {
  const dir = new BundleFixture()
    .withConfig((c) => c.bundle.linux.deb.depends.push("libfoo"))
    .build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), [
    "bundle.linux.deb.depends has unexpected libfoo",
  ]);
});

test("resource not mapped", () => {
  const dir = new BundleFixture()
    .withConfig((c) => delete c.bundle.resources["../node_modules/@fontsource/inter/LICENSE"])
    .build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), [
    "bundle.resources must map ../node_modules/@fontsource/inter/LICENSE to licenses/Inter-OFL.txt",
  ]);
});

test("resource source missing", () => {
  const dir = new BundleFixture().without("crates/tallyhour-export/assets/fonts/OFL.txt").build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), [
    "resource ../crates/tallyhour-export/assets/fonts/OFL.txt does not exist",
  ]);
});

test("macOS minimum", () => {
  const dir = new BundleFixture()
    .withConfig((c) => delete c.bundle.macOS.minimumSystemVersion)
    .build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), [
    "bundle.macOS.minimumSystemVersion must be 13.0",
  ]);
});

test("macOS signing identity", () => {
  const dir = new BundleFixture().withConfig((c) => delete c.bundle.macOS.signingIdentity).build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), [
    'bundle.macOS.signingIdentity must be "-"',
  ]);
});

test("desktop template path", () => {
  const dir = new BundleFixture()
    .withConfig((c) => (c.bundle.linux.deb.desktopTemplate = "other.desktop"))
    .build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), [
    "bundle.linux.deb.desktopTemplate must be bundle/tallyhour.desktop",
  ]);
});

test("desktop template without Exec", () => {
  const lines = DESKTOP_LINES.filter((l) => !l.startsWith("Exec="));
  const dir = new BundleFixture().withDesktopLines(lines).build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), ["desktop template needs Exec=tallyhour"]);
});

test("icon list", () => {
  const dir = new BundleFixture().withConfig((c) => (c.bundle.icon = [])).build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), [
    `bundle.icon must list ${ICON_FILES.join(", ")}`,
  ]);
});

test("icon of the wrong size", () => {
  const dir = new BundleFixture().withIcon("icons/32x32.png", 64, 64).build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), [
    "icon icons/32x32.png is 64x64, expected 32x32",
  ]);
});

test("icon file missing", () => {
  const dir = new BundleFixture().without("src-tauri/icons/icon.icns").build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), ["icon icons/icon.icns does not exist"]);
});

test("desktop template with CRLF line endings passes", () => {
  const lines = [...DESKTOP_LINES, "Comment={{comment}}"];
  const dir = new BundleFixture().withDesktopLines(lines).withLineEnding("\r\n").build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), []);
});

test("missing config file", () => {
  const dir = new BundleFixture().without("src-tauri/tauri.conf.json").build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), [
    "tauri.conf.json is missing or is not valid JSON",
  ]);
});

test("invalid config JSON", () => {
  const dir = new BundleFixture().withRawConfig("{ nope").build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), [
    "tauri.conf.json is missing or is not valid JSON",
  ]);
});
