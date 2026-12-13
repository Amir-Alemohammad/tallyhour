import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { CARGO_PATH, CHANGELOG_PATH, PACKAGE_PATH, TAURI_PATH } from "../../constants/version.mjs";

/** Builds a temporary repo root holding the four version-bearing files, then lets a test break one. */
export class VersionFixture {
  static #roots = [];

  /** Removes every temp tree created by `build()`. */
  static cleanup() {
    for (const root of VersionFixture.#roots.splice(0)) {
      rmSync(root, { recursive: true, force: true });
    }
  }

  #version;
  #files;

  constructor(version = "0.1.0") {
    this.#version = version;
    this.#files = {
      tauri: this.#tauri(version),
      cargo: this.#cargo(version),
      changelog: `# Changelog\n\n## [${version}] - Unreleased\n`,
    };
  }

  /** `changelog` takes a full heading line and `cargoRaw` the whole file; the other files take a version. */
  set(file, value) {
    const builders = {
      tauri: (v) => this.#tauri(v),
      cargo: (v) => this.#cargo(v),
      cargoRaw: (text) => text,
      changelog: (heading) => `# Changelog\n\n${heading}\n`,
    };
    this.#files[file === "cargoRaw" ? "cargo" : file] = builders[file](value);
    return this;
  }

  build() {
    const root = mkdtempSync(join(tmpdir(), "version-fixture-"));
    VersionFixture.#roots.push(root);
    this.#write(root, PACKAGE_PATH, JSON.stringify({ name: "tallyhour", version: this.#version }));
    this.#write(root, TAURI_PATH, this.#files.tauri);
    this.#write(root, CARGO_PATH, this.#files.cargo);
    this.#write(root, CHANGELOG_PATH, this.#files.changelog);
    return root;
  }

  #tauri(version) {
    return JSON.stringify({ productName: "Tallyhour", version });
  }

  #cargo(version) {
    return `[package]\nname = "tallyhour"\nversion = "${version}"\n\n[dependencies]\nserde = { version = "9.9.9" }\nversion = "9.9.9"\n`;
  }

  #write(root, path, content) {
    const full = join(root, path);
    mkdirSync(dirname(full), { recursive: true });
    writeFileSync(full, content);
  }
}
