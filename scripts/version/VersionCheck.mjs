import { readFileSync } from "node:fs";
import { join } from "node:path";
import {
  CARGO_PATH,
  CHANGELOG_PATH,
  PACKAGE_PATH,
  TAG_PATTERN,
  TAURI_PATH,
} from "../constants/version.mjs";

/** Checks that every file carrying the app version agrees, and that a release tag matches it. */
export class VersionCheck {
  #rootDir;
  #failures = [];
  #version = null;

  constructor(rootDir) {
    this.#rootDir = rootDir;
  }

  /** The reference version from package.json, set by `run()`. */
  get version() {
    return this.#version;
  }

  /** @returns {string[]} one message per failure; empty when everything agrees */
  run(tag) {
    this.#failures = [];
    const version = this.#readJsonVersion(PACKAGE_PATH);
    this.#version = version;
    if (version === null) {
      return this.#failures;
    }
    this.#expectSame(TAURI_PATH, this.#readJsonVersion(TAURI_PATH), version);
    this.#expectSame(CARGO_PATH, this.#readCargoVersion(), version);
    this.#checkChangelog(version);
    if (tag !== undefined) {
      this.#checkTag(tag, version);
    }
    return this.#failures;
  }

  #readJsonVersion(path) {
    const text = this.#read(path);
    try {
      const version = JSON.parse(text).version;
      if (typeof version === "string") {
        return version;
      }
    } catch {
      // falls through to the message below
    }
    this.#fail(`${path} is missing or is not valid JSON with a version`);
    return null;
  }

  #readCargoVersion() {
    const text = this.#read(CARGO_PATH);
    const match = this.#packageTable(text).match(/^version\s*=\s*"([^"]+)"/m);
    if (match === null) {
      this.#fail(`${CARGO_PATH} is missing or has no version in [package]`);
      return null;
    }
    return match[1];
  }

  /** The `[package]` table body, up to the next `[` header. */
  #packageTable(text) {
    const lines = text.split(/\r?\n/);
    const start = lines.findIndex((line) => line.trim() === "[package]");
    if (start === -1) {
      return "";
    }
    const rest = lines.slice(start + 1);
    const end = rest.findIndex((line) => line.trimStart().startsWith("["));
    return (end === -1 ? rest : rest.slice(0, end)).join("\n");
  }

  #checkChangelog(version) {
    const heading = `## [${version}]`;
    const hasSection = this.#read(CHANGELOG_PATH)
      .split(/\r?\n/)
      .some((line) => line.startsWith(heading));
    if (!hasSection) {
      this.#fail(`${CHANGELOG_PATH} has no ${heading} section`);
    }
  }

  #checkTag(tag, version) {
    if (!TAG_PATTERN.test(tag)) {
      this.#fail(`tag ${tag} must look like vX.Y.Z`);
    } else if (tag !== `v${version}`) {
      this.#fail(`tag ${tag} does not match version ${version}`);
    }
  }

  #expectSame(path, found, expected) {
    if (found !== null && found !== expected) {
      this.#fail(`${path} has ${found}, ${PACKAGE_PATH} has ${expected}`);
    }
  }

  #read(path) {
    try {
      return readFileSync(join(this.#rootDir, path), "utf8");
    } catch {
      return "";
    }
  }

  #fail(message) {
    this.#failures.push(message);
  }
}
