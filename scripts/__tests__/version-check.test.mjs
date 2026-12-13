import assert from "node:assert/strict";
import test, { after } from "node:test";
import { VersionCheck } from "../version/VersionCheck.mjs";
import { VersionFixture } from "./support/VersionFixture.mjs";

after(() => VersionFixture.cleanup());

test("all files agree", () => {
  assert.deepEqual(new VersionCheck(new VersionFixture().build()).run(), []);
});

test("tauri.conf differs", () => {
  const dir = new VersionFixture().set("tauri", "0.1.1").build();
  assert.deepEqual(new VersionCheck(dir).run(), [
    "src-tauri/tauri.conf.json has 0.1.1, package.json has 0.1.0",
  ]);
});

test("Cargo.toml differs, dependency versions ignored", () => {
  const dir = new VersionFixture().set("cargo", "0.2.0").build();
  assert.deepEqual(new VersionCheck(dir).run(), [
    "src-tauri/Cargo.toml has 0.2.0, package.json has 0.1.0",
  ]);
});

test("Cargo.toml commented version line in [package] is ignored", () => {
  const cargo = '[package]\nname = "tallyhour"\n# version = "9.9.9"\nversion = "0.1.0"\n';
  const dir = new VersionFixture().set("cargoRaw", cargo).build();
  assert.deepEqual(new VersionCheck(dir).run(), []);
});

test("no changelog section", () => {
  const dir = new VersionFixture().set("changelog", "## [0.0.9] - 2026-11-01").build();
  assert.deepEqual(new VersionCheck(dir).run(), ["CHANGELOG.md has no ## [0.1.0] section"]);
});

test("matching tag", () => {
  assert.deepEqual(new VersionCheck(new VersionFixture().build()).run("v0.1.0"), []);
});

test("other tag", () => {
  assert.deepEqual(new VersionCheck(new VersionFixture().build()).run("v0.2.0"), [
    "tag v0.2.0 does not match version 0.1.0",
  ]);
});

test("tag without v", () => {
  assert.deepEqual(new VersionCheck(new VersionFixture().build()).run("0.1.0"), [
    "tag 0.1.0 must look like vX.Y.Z",
  ]);
});

test("missing files give a message, not a stack", () => {
  const dir = new VersionFixture().build();
  assert.deepEqual(new VersionCheck(`${dir}/nowhere`).run(), [
    "package.json is missing or is not valid JSON with a version",
  ]);
});
