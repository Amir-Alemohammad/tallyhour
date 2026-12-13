import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import {
  DEB_DEPENDS,
  DESKTOP_LINES,
  DESKTOP_TEMPLATE,
  ICON_FILES,
  ICON_SIZES,
  IDENTIFIER,
  MACOS_MINIMUM,
  MACOS_SIGNING_IDENTITY,
  PNG_SIGNATURE,
  PRODUCT_NAME,
  RESOURCES,
  TARGETS,
} from "../constants/bundle.mjs";

/** Validates the bundle settings of `tauri.conf.json` against the expected release values. */
export class BundleConfigChecker {
  #tauriDir;
  #config;
  #failures = [];

  constructor(tauriDir) {
    this.#tauriDir = tauriDir;
  }

  /** @returns {string[]} one message per failure; empty when everything passes */
  run() {
    this.#failures = [];
    if (!this.#loadConfig()) {
      return this.#failures;
    }
    this.#checkIdentity();
    this.#checkTargets();
    this.#checkDepends();
    this.#checkResources();
    this.#checkMacOS();
    this.#checkDesktopTemplate();
    this.#checkIcons();
    return this.#failures;
  }

  #loadConfig() {
    try {
      this.#config = JSON.parse(readFileSync(join(this.#tauriDir, "tauri.conf.json"), "utf8"));
      return true;
    } catch {
      this.#fail("tauri.conf.json is missing or is not valid JSON");
      return false;
    }
  }

  get #bundle() {
    return this.#config.bundle ?? {};
  }

  #fail(message) {
    this.#failures.push(message);
  }

  #exists(relativePath) {
    return existsSync(join(this.#tauriDir, relativePath));
  }

  #checkIdentity() {
    if (this.#config.productName !== PRODUCT_NAME) {
      this.#fail(`productName must be ${PRODUCT_NAME}`);
    }
    if (this.#config.identifier !== IDENTIFIER) {
      this.#fail(`identifier must be ${IDENTIFIER}`);
    }
  }

  #checkTargets() {
    if (JSON.stringify(this.#bundle.targets) !== JSON.stringify(TARGETS)) {
      this.#fail(`bundle.targets must be ${JSON.stringify(TARGETS)}`);
    }
  }

  #checkDepends() {
    const depends = this.#bundle.linux?.deb?.depends ?? [];
    for (const expected of DEB_DEPENDS) {
      if (!depends.includes(expected)) {
        this.#fail(`bundle.linux.deb.depends is missing ${expected}`);
      }
    }
    for (const found of depends.filter((name) => !DEB_DEPENDS.includes(name))) {
      this.#fail(`bundle.linux.deb.depends has unexpected ${found}`);
    }
  }

  #checkResources() {
    const mapped = this.#bundle.resources ?? {};
    for (const [source, target] of Object.entries(RESOURCES)) {
      if (mapped[source] !== target) {
        this.#fail(`bundle.resources must map ${source} to ${target}`);
      } else if (!this.#exists(source)) {
        this.#fail(`resource ${source} does not exist`);
      }
    }
  }

  #checkMacOS() {
    const macOS = this.#bundle.macOS ?? {};
    if (macOS.minimumSystemVersion !== MACOS_MINIMUM) {
      this.#fail(`bundle.macOS.minimumSystemVersion must be ${MACOS_MINIMUM}`);
    }
    if (macOS.signingIdentity !== MACOS_SIGNING_IDENTITY) {
      this.#fail(`bundle.macOS.signingIdentity must be "${MACOS_SIGNING_IDENTITY}"`);
    }
  }

  #checkDesktopTemplate() {
    if (this.#bundle.linux?.deb?.desktopTemplate !== DESKTOP_TEMPLATE) {
      this.#fail(`bundle.linux.deb.desktopTemplate must be ${DESKTOP_TEMPLATE}`);
    }
    if (!this.#exists(DESKTOP_TEMPLATE)) {
      this.#fail(`desktop template ${DESKTOP_TEMPLATE} does not exist`);
      return;
    }
    const lines = readFileSync(join(this.#tauriDir, DESKTOP_TEMPLATE), "utf8").split(/\r?\n/);
    for (const line of DESKTOP_LINES.filter((expected) => !lines.includes(expected))) {
      this.#fail(`desktop template needs ${line}`);
    }
  }

  #checkIcons() {
    if (JSON.stringify(this.#bundle.icon) !== JSON.stringify(ICON_FILES)) {
      this.#fail(`bundle.icon must list ${ICON_FILES.join(", ")}`);
    }
    for (const file of ICON_FILES) {
      if (!this.#exists(file)) {
        this.#fail(`icon ${file} does not exist`);
      } else if (file in ICON_SIZES) {
        this.#checkPngSize(file, ICON_SIZES[file]);
      }
    }
  }

  #checkPngSize(file, expected) {
    const bytes = readFileSync(join(this.#tauriDir, file));
    if (bytes.length < 24 || !bytes.subarray(0, 8).equals(PNG_SIGNATURE)) {
      this.#fail(`icon ${file} is not a PNG`);
      return;
    }
    const width = bytes.readUInt32BE(16);
    const height = bytes.readUInt32BE(20);
    if (width !== expected || height !== expected) {
      this.#fail(`icon ${file} is ${width}x${height}, expected ${expected}x${expected}`);
    }
  }
}
