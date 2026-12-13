import { deflateSync } from "node:zlib";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import {
  COMMENT_LINE,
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
} from "../../constants/bundle.mjs";

/** Builds a temporary, valid `src-tauri` tree that a test can then break. */
export class BundleFixture {
  static #roots = [];

  /** Removes every temp tree created by `build()`. */
  static cleanup() {
    for (const root of BundleFixture.#roots.splice(0)) {
      rmSync(root, { recursive: true, force: true });
    }
  }

  #mutations = [];
  #rawConfig = null;
  #lineEnding = "\n";
  #desktopLines = [...DESKTOP_LINES, COMMENT_LINE];
  #icons = new Map(Object.entries(ICON_SIZES).map(([path, size]) => [path, [size, size]]));
  #removed = [];

  withConfig(mutate) {
    this.#mutations.push(mutate);
    return this;
  }

  withDesktopLines(lines) {
    this.#desktopLines = lines;
    return this;
  }

  withRawConfig(text) {
    this.#rawConfig = text;
    return this;
  }

  withLineEnding(lineEnding) {
    this.#lineEnding = lineEnding;
    return this;
  }

  withIcon(pathInTauriDir, width, height) {
    this.#icons.set(pathInTauriDir, [width, height]);
    return this;
  }

  without(pathFromRoot) {
    this.#removed.push(pathFromRoot);
    return this;
  }

  build() {
    const root = mkdtempSync(join(tmpdir(), "bundle-fixture-"));
    BundleFixture.#roots.push(root);
    const tauriDir = join(root, "src-tauri");
    this.#write(join(tauriDir, "tauri.conf.json"), this.#configText());
    this.#write(
      join(tauriDir, DESKTOP_TEMPLATE),
      this.#desktopLines.join(this.#lineEnding) + this.#lineEnding,
    );
    for (const source of Object.keys(RESOURCES)) {
      this.#write(join(tauriDir, source), "license text\n");
    }
    this.#writeIcons(tauriDir);
    for (const path of this.#removed) {
      rmSync(join(root, path), { force: true });
    }
    return tauriDir;
  }

  #configText() {
    if (this.#rawConfig !== null) {
      return this.#rawConfig;
    }
    const config = {
      productName: PRODUCT_NAME,
      identifier: IDENTIFIER,
      bundle: {
        targets: [...TARGETS],
        icon: [...ICON_FILES],
        resources: { ...RESOURCES },
        linux: { deb: { depends: [...DEB_DEPENDS], desktopTemplate: DESKTOP_TEMPLATE } },
        macOS: { minimumSystemVersion: MACOS_MINIMUM, signingIdentity: MACOS_SIGNING_IDENTITY },
      },
    };
    this.#mutations.forEach((mutate) => mutate(config));
    return JSON.stringify(config, null, 2);
  }

  #writeIcons(tauriDir) {
    for (const [path, [width, height]] of this.#icons) {
      this.#write(join(tauriDir, path), this.#png(width, height));
    }
    for (const stub of ["icons/icon.icns", "icons/icon.ico"]) {
      this.#write(join(tauriDir, stub), "stub");
    }
  }

  #png(width, height) {
    const header = Buffer.alloc(13);
    header.writeUInt32BE(width, 0);
    header.writeUInt32BE(height, 4);
    return Buffer.concat([
      PNG_SIGNATURE,
      this.#chunk("IHDR", header),
      this.#chunk("IDAT", deflateSync(Buffer.alloc(1))),
    ]);
  }

  #chunk(type, data) {
    const length = Buffer.alloc(4);
    length.writeUInt32BE(data.length);
    return Buffer.concat([length, Buffer.from(type), data, Buffer.alloc(4)]);
  }

  #write(path, content) {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, content);
  }
}
