# Tallyhour Plan 9: Release Pipeline and README — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make Tallyhour shippable. Finish the bundle metadata and icons, ship every font license and the MIT license inside each package, add CI and a tag-triggered draft-release workflow, add local checks for the bundle config, the version and the built packages, and rewrite the README for users.

**Architecture:**
- **One bundle config serves all three packages.** `tauri.conf.json` holds the metadata, the `.deb` dependencies, a desktop template and one `bundle.resources` map. That map puts every license under `licenses/` in the `.deb`, the `.AppImage` and the `.app` inside the `.dmg`.
- **Static checks run before any build.** These are small Node classes under `scripts/`, tested with `node:test`, with no new dependency:
  - `BundleConfigChecker` checks the config, the desktop template, the icon files and that every resource source exists.
  - `VersionCheck` checks that `package.json`, `tauri.conf.json`, `src-tauri/Cargo.toml` and `CHANGELOG.md` agree, and, given a tag, that the tag matches.
- **Package checks run after a build.** Three bash scripts:
  - `inspect-licenses.sh` checks that an unpacked tree holds every `licenses/` file;
  - `inspect-deb.sh` checks the control fields, the binary, the desktop file and the icon, then calls the licenses check;
  - `inspect-appimage.sh` extracts the AppImage, then calls the licenses check.
- **CI and release share one composite setup action.** CI lints and tests on pushes to `main` and on pull requests. Release runs on `vX.Y.Z` tags: it checks the version, builds with `tauri-action` into a **draft** release, then inspects the built packages. The owner publishes the draft.

**Tech Stack:**
- Tauri 2.13.1 bundler: `@tauri-apps/cli 2.13.1` and `tauri-utils 2.11.1`. These config fields were verified in the local `~/.cargo/registry` copy: `bundle.resources` (map form), `bundle.linux.deb.depends`, `bundle.linux.deb.desktopTemplate`, `bundle.macOS.minimumSystemVersion`, `bundle.macOS.signingIdentity`, `bundle.publisher`, `copyright`, `category`, `shortDescription` and `longDescription`.
- `tauri build --bundles <list>` and `tauri icon <svg> -o <dir>` were verified with the local CLI's `--help`.
- Node 23.6.0 (`node:test`, `node:assert/strict`), bash, `dpkg-deb`, and `desktop-file-validate` (present locally; optional in the script).
- **No new crate and no new npm package.**
- GitHub Actions. **No action version can be verified locally.** Each one is named by its major tag and marked *verify at execution*:
  - `actions/checkout@v4`
  - `actions/setup-node@v4`
  - `pnpm/action-setup@v4`
  - `Swatinem/rust-cache@v2`
  - `tauri-apps/tauri-action@v0`
  - runner images `ubuntu-24.04` and `macos-15`

**Spec:** `docs/superpowers/specs/2026-12-13-tallyhour-design.md`, sections:
- 1: the repository is public, and teammates install their own copy.
- 3: platforms (Ubuntu 24.04+ GNOME, macOS 13+ Apple Silicon and Intel), data paths, offline only, the memory limit, clean code, MIT.
- 5: "Releases: GitHub Actions builds installers on every version tag and publishes them to GitHub Releases."
- 11: CI runs the suites, and local tests run one file at a time.
- 12: the Linux tray uses AppIndicator.
- 14 Releases: **binding**.

Run notes (`.superpowers/sdd/RUN.md`) and the plan 7 hand-over: OFL.txt ships in every package, the `.deb` depends on `libayatana-appindicator3-1`, and the README notes the GNOME AppIndicator extension.

**Plan series:** plan 9 of 9. Starts from `main` after plans 6 (Calendar), 7 (Tray, idle, reminders) and 8 (Import, backup) are merged. It uses:
- from plan 7: the `tray-icon` feature, which loads `libayatana-appindicator3` at run time on Linux, and the notification plugin;
- from plan 8: backup, restore and the safety copy in the data folder, which the README describes.

This plan changes no Rust or Svelte source.

## Decisions (spec readings, recorded for the owner)

- **D1. No updater.** Spec 3 says "The app makes no network calls". Users get new versions from GitHub Releases by hand.
- **D2. Licenses ship through `bundle.resources`.** One map covers the `.deb` (under `/usr/lib/Tallyhour/`), the AppImage (the same tree) and the `.app` (`Contents/Resources/`). Five files go under `licenses/`:
  - `NotoSans-OFL.txt`, from `crates/tallyhour-export/assets/fonts/OFL.txt` (the PDF fonts, which are compiled in with `include_bytes!`);
  - `Inter-OFL.txt`, `JetBrainsMono-OFL.txt` and `SpaceGrotesk-OFL.txt`, from `node_modules/@fontsource/*/LICENSE`. The UI fonts are compiled into `ui/dist`, and the run notes missed them. All three are OFL-1.1, which requires the license to travel with the font;
  - `LICENSE` (Tallyhour, MIT).

  Each file gets its own name, because four of them are "OFL.txt" with different copyright lines.
- **D3. Releases are drafts.** `tauri-action` creates a draft release and uploads to it. The package checks then run on the same runner. A red check means: do not publish that draft. Nothing reaches users until the owner clicks Publish.
- **D4. Two macOS `.dmg` files, `aarch64` and `x64`, not one universal build.** Spec 14 says "for Apple Silicon and Intel". Separate builds run in parallel, need no `lipo` step, and are each half the size. The README tells users which one to pick.
- **D5. macOS builds are ad-hoc signed (`signingIdentity: "-"`), not unsigned.** The spec requires no Apple signing, and ad-hoc signing needs no secret. Without any signature, macOS on Apple Silicon reports a downloaded app as "damaged". With ad-hoc signing it shows the normal "cannot verify the developer" prompt, which the README explains how to pass. *Verify at execution* (owner check 6).
- **D6. `bundle.macOS.minimumSystemVersion = "13.0"`**, from spec 3. The default would be 10.13.
- **D7. The build checks run per crate in CI, one thread each:** `cargo test -p <crate> -- --test-threads=1`, four steps in one job so the compile is shared. The UI runs `pnpm test` (`--no-file-parallelism`). Spec 11 lets CI run suites. This follows the owner's per-crate wording.
- **D8. CI adds a macOS clippy job.** The macOS-only code from plan 7 (`mac_idle.rs`, the template tray icon) never compiles on Linux. Cost: macOS minutes count 10× on a private repo (owner check 2).
- **D9. CI triggers on `push` to `main` and on `pull_request`**, instead of every push. This stops each PR commit from running twice. A `concurrency` group cancels outdated runs.
- **D10. The local package check is one debug `.deb`:** `pnpm tauri build --debug --bundles deb`. It reuses the dev build cache. The tree it packs (desktop file, icons, resources, `Depends`) is the same as a release build's. CI makes the real release builds.
- **D11. The desktop template** fixes `Categories=Office;ProjectManagement;` and `StartupWMClass=tallyhour`, as in Dropify. The bundler's default would say nothing about the category.
- **D12. The version stays 0.1.0.** `CHANGELOG.md` starts with `## [0.1.0] - Unreleased`. The owner puts the date in before tagging (owner check 3).
- **D13. The README screenshots become real UI captures** from `pnpm vite:mock`, which is the real Svelte app with mock data. The file names stay the same, and a Calendar capture is added. The README's "screenshots come from the design mockup" status line goes, together with the Roadmap.
- **D14. The README has no personal data.** Links to releases are relative (`../../releases/latest`), so no slug is needed at all. Copyright lines say "Tallyhour contributors", as `LICENSE` does.
- **D15. Out of scope for 0.1.0: a generated THIRD_PARTY_NOTICES file for the Rust crates and npm packages.** Dropify has a generator (`scripts/notices/`). This is owner check 8, to decide before the repo goes public.

## Global Constraints

- **The executor never pushes, tags, publishes or changes the repo's visibility.**
  - No `git push`, no `git tag`, no `gh` commands, and no step that triggers CI.
  - This plan only writes files and makes local commits. The owner pushes and publishes.
- **Spec 14, verbatim targets:** Ubuntu: `.deb` and `.AppImage` (x86_64). macOS: `.dmg` for Apple Silicon and Intel. Version tags `vX.Y.Z` trigger the build. Pushes and pull requests run lint and tests.
- **Platforms (spec 3):** Ubuntu 24.04+ with GNOME. macOS 13+.
- **App identity (unchanged):**
  - `productName` `Tallyhour`;
  - `identifier` `app.tallyhour.Tallyhour`;
  - binary and `.deb` package `tallyhour`;
  - version `0.1.0`;
  - license MIT, copyright `Copyright (c) 2026 Tallyhour contributors`.
- **Data paths (spec 3), quoted in the README:**
  - Linux: `~/.local/share/tallyhour/tallyhour.db`
  - macOS: `~/Library/Application Support/tallyhour/tallyhour.db`
- **No personal data.** No owner name or email in the README, CHANGELOG, bundle metadata or workflows.
- **Pins:**
  - crates and npm packages stay exact; this plan adds none;
  - actions: replace each major tag with the newest exact release (`vX.Y.Z`) when the executor can look it up. Otherwise keep the major tag with a trailing `# verify at execution` comment, and log it under owner check 1.
- **Memory-limited machine** (hard rule):
  - one test file per command: `node --test <one file>`, `cargo test -p <crate> --test <file> -- --test-threads=1`, `npx vitest run --config ui/vite.config.ts <file> --no-file-parallelism`;
  - never a whole suite locally;
  - the only build is Task 8's debug `.deb`. Run `free -m` first, and stop if less than 3 GB is available. `.cargo/config.toml` keeps `jobs = 2`.
- **Clean code** (hard rule) for scripts:
  - one responsibility per file;
  - logic in classes under `scripts/<area>/`;
  - expected values in `scripts/constants/`;
  - CLI entry files only parse arguments and print results.
- **Bash scripts:**
  - `#!/usr/bin/env bash` and `set -euo pipefail`;
  - a usage line on a wrong argument count;
  - every failure goes to stderr as `FAIL: <what>`, and the script exits 1 after it has listed all failures;
  - success prints one `… OK` line.
- **Formatting:** `pnpm lint` checks Prettier on `.github/`, `scripts/`, `README.md` and `CHANGELOG.md`. Run `pnpm exec prettier --write <files>` on every file you touch before committing.

## Review Focus

1. **An Ubuntu user installs the `.deb` on a machine that has never had the AppIndicator library.** Expected: apt pulls in `libayatana-appindicator3-1`, and the tray works. Tests: Task 1 (`missing appindicator depend`), Task 4 (`inspect-deb.sh` reads `Depends`), Task 8 (the real `.deb`).
2. **A tag that does not match the app version** (`v0.1.1` pushed while the files say 0.1.0, or `0.1.0` without the `v`). Expected: the release fails before any build, with a message naming both values. Tests: Task 3 and Task 6 (the `version` job).
3. **A package without a font license.** For example, a resource path breaks after a dependency moves, or an AppImage or `.app` drops resources. Expected: the build fails, or the inspection fails, before anyone publishes. Tests: Task 1 (`resource source missing`), Task 4 (the inspect script on an empty tree), Task 6 (an inspection after each build), Task 8.
4. **A macOS user opens the unsigned `.dmg`** on 13, 14 or 15, on Apple Silicon or Intel. Expected: the README's steps get the app open, including the "damaged" fallback. They pick the right `.dmg` from its file name. Covered by Task 7 (exact copy) and owner check 6.
5. **The GNOME app grid and dock.** Expected: they show the Tallyhour icon, not a generic one, and the window groups under it. Tests: Task 1 (desktop template lines), Task 4 (`Icon=` matches an installed icon file), Task 8. Owner check 4 covers X11 and Wayland.

---

## File structure

```
.github/
  actions/setup-build/action.yml     Linux libs, Rust toolchain + cache, pnpm, Node, pnpm install
  workflows/ci.yml                   rewritten: rust-lint, rust-test, ui, macos-clippy
  workflows/release.yml              version gate, 3-way build matrix, draft release, package checks
scripts/
  make-icons.sh                      every bundle icon from src-tauri/icons/app-icon.svg
  check-bundle-config.mjs            CLI for BundleConfigChecker  (pnpm check:bundle)
  check-version.mjs                  CLI for VersionCheck         (pnpm check:version [--tag vX.Y.Z])
  constants/bundle.mjs               expected bundle values
  constants/version.mjs              version file paths
  bundle/BundleConfigChecker.mjs
  version/VersionCheck.mjs
  inspect-licenses.sh                <dir>: every licenses/ file is present
  inspect-deb.sh                     <deb>: control fields, binary, desktop file, icon, licenses
  inspect-appimage.sh                <AppImage>: extract, then the licenses check
  __tests__/bundle-config.test.mjs
  __tests__/version-check.test.mjs
  __tests__/support/BundleFixture.mjs
  __tests__/support/VersionFixture.mjs
src-tauri/
  tauri.conf.json                    bundle metadata, resources, deb, macOS
  bundle/tallyhour.desktop           desktop template
  icons/*                            regenerated from app-icon.svg
package.json                         + check:bundle, check:version, test:scripts, icons
CHANGELOG.md                         new
README.md                            rewritten for users
docs/images/preview-{reports,tracker,calendar}-dark.png
```

---

### Task 1: Bundle config checker

**Files:**
- Create: `scripts/constants/bundle.mjs`, `scripts/bundle/BundleConfigChecker.mjs`, `scripts/check-bundle-config.mjs`, `scripts/__tests__/support/BundleFixture.mjs`, `scripts/__tests__/bundle-config.test.mjs`
- Modify: `package.json` (scripts)

**Interfaces:**
- Produces:
  - In `scripts/constants/bundle.mjs`:
    - `PRODUCT_NAME = "Tallyhour"`
    - `IDENTIFIER = "app.tallyhour.Tallyhour"`
    - `TARGETS = ["deb", "appimage", "dmg"]`
    - `DEB_DEPENDS = ["libwebkit2gtk-4.1-0", "libayatana-appindicator3-1"]`
    - `MACOS_MINIMUM = "13.0"`
    - `MACOS_SIGNING_IDENTITY = "-"`
    - `DESKTOP_TEMPLATE = "bundle/tallyhour.desktop"`
    - `RESOURCES`, the map below
    - `ICON_SIZES = { "icons/32x32.png": 32, "icons/64x64.png": 64, "icons/128x128.png": 128, "icons/128x128@2x.png": 256, "icons/icon.png": 512 }`
    - `ICON_FILES`: those five, plus `icons/icon.icns` and `icons/icon.ico`, in the order of `bundle.icon`
    - `DESKTOP_LINES`: the exact lines that Task 2's template must contain, every line except `Comment={{comment}}`
  - `RESOURCES` (keys are relative to `src-tauri/`):
    ```js
    {
      "../LICENSE": "licenses/LICENSE",
      "../crates/tallyhour-export/assets/fonts/OFL.txt": "licenses/NotoSans-OFL.txt",
      "../node_modules/@fontsource/inter/LICENSE": "licenses/Inter-OFL.txt",
      "../node_modules/@fontsource/jetbrains-mono/LICENSE": "licenses/JetBrainsMono-OFL.txt",
      "../node_modules/@fontsource/space-grotesk/LICENSE": "licenses/SpaceGrotesk-OFL.txt",
    }
    ```
  - `class BundleConfigChecker { constructor(tauriDir: string); run(): string[] }`. It returns one message per failure, and an empty array when everything passes. Private methods, one per check: identity, targets, depends, resources, macOS, desktop template, icons.
  - `pnpm check:bundle` runs `node scripts/check-bundle-config.mjs`. It prints `FAIL: <message>` for each failure and exits 1, or prints `Bundle configuration OK`.
  - `pnpm test:scripts` runs `node --test --test-concurrency=1 "scripts/__tests__/*.test.mjs"`. This is for CI. Locally, run one file at a time.
  - `class BundleFixture { constructor(); withConfig(mutate: (config) => void): this; withDesktopLines(lines: string[]): this; withIcon(pathInTauriDir: string, width: number, height: number): this; without(pathFromRoot: string): this; build(): string }`.
    - It creates a temp root with `src-tauri/`, and `build()` returns that `src-tauri` path.
    - By default the fixture is **valid**: a config built from the constants, the desktop template, every resource source file, PNG icons with a correct IHDR at the expected sizes, and stub `.icns` and `.ico` files.

- [ ] **Step 1: Write the failing tests** in `scripts/__tests__/bundle-config.test.mjs` (`node:test`, `node:assert/strict`). Exact messages:

```js
test("a valid bundle passes", () => {
  assert.deepEqual(new BundleConfigChecker(new BundleFixture().build()).run(), []);
});
test("wrong targets", () => {
  const dir = new BundleFixture().withConfig((c) => (c.bundle.targets = ["deb"])).build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), ['bundle.targets must be ["deb","appimage","dmg"]']);
});
test("missing appindicator depend", () => {
  const dir = new BundleFixture()
    .withConfig((c) => (c.bundle.linux.deb.depends = ["libwebkit2gtk-4.1-0"]))
    .build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), [
    "bundle.linux.deb.depends is missing libayatana-appindicator3-1",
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
  const dir = new BundleFixture().withConfig((c) => delete c.bundle.macOS.minimumSystemVersion).build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), ["bundle.macOS.minimumSystemVersion must be 13.0"]);
});
test("desktop template without Exec", () => {
  const lines = DESKTOP_LINES.filter((l) => !l.startsWith("Exec="));
  const dir = new BundleFixture().withDesktopLines(lines).build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), ["desktop template needs Exec=tallyhour"]);
});
test("icon of the wrong size", () => {
  const dir = new BundleFixture().withIcon("icons/32x32.png", 64, 64).build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), ["icon icons/32x32.png is 64x64, expected 32x32"]);
});
test("icon file missing", () => {
  const dir = new BundleFixture().without("src-tauri/icons/icon.icns").build();
  assert.deepEqual(new BundleConfigChecker(dir).run(), ["icon icons/icon.icns does not exist"]);
});
```

Also add one test each for the remaining messages, with the same shape:
- `productName must be Tallyhour`
- `identifier must be app.tallyhour.Tallyhour`
- `bundle.icon must list icons/32x32.png, …` (the `ICON_FILES` joined by `, `)
- `bundle.linux.deb.desktopTemplate must be bundle/tallyhour.desktop`
- `bundle.macOS.signingIdentity must be "-"`
- `bundle.linux.deb.depends has unexpected libfoo`

- [ ] **Step 2: Run the tests and see them fail.** `node --test scripts/__tests__/bundle-config.test.mjs`. Expected: FAIL, because the modules cannot be found.
- [ ] **Step 3: Implement** the constants, `BundleFixture`, `BundleConfigChecker` and the CLI file.
  - PNG size: check the 8-byte PNG signature, then read width and height with `readUInt32BE(16)` and `readUInt32BE(20)`.
  - Desktop lines: compare whole lines (`split("\n")`).
  - Resource sources resolve against `tauriDir`.
- [ ] **Step 4: Run the tests and see them pass.** Same command. Expected: all pass.
- [ ] **Step 5: Run the checker on the real repo.** `pnpm check:bundle`. Expected: exit 1, listing failures for the metadata Task 2 adds (depends, resources, macOS, desktop template). This shows the checker reads the real config.
- [ ] **Step 6: Format, lint and commit.** `pnpm exec prettier --write scripts package.json && pnpm exec eslint scripts`, then `git add scripts package.json && git commit -m "build: bundle config checker"`.

---

### Task 2: Icons from one source, and the bundle metadata

**Files:**
- Create: `scripts/make-icons.sh`, `src-tauri/bundle/tallyhour.desktop`
- Modify: `src-tauri/tauri.conf.json` (`bundle` only), `src-tauri/icons/*` (regenerated), `package.json` (`"icons": "bash scripts/make-icons.sh"`)

**Interfaces:**
- Consumes: the Task 1 constants and `pnpm check:bundle`.
- Produces: the final `bundle` block. Tasks 4, 6 and 8 rely on the resource targets under `licenses/` and on the desktop template.

- [ ] **Step 1: Write `scripts/make-icons.sh`** (no arguments). It runs `pnpm tauri icon src-tauri/icons/app-icon.svg -o "$tmp"` into a `mktemp -d`, removed on exit. It then copies only the seven `ICON_FILES` names into `src-tauri/icons/`. The Android, iOS and Windows Store extras are left behind.
- [ ] **Step 2: Run it.** `pnpm icons`, then `file src-tauri/icons/*`. Expected: 32, 64, 128, 256 and 512 px RGBA PNGs, plus `icon.icns` and `icon.ico`. `git status` shows no new files in `src-tauri/icons/`.
- [ ] **Step 3: Write the desktop template**, exactly:

```
[Desktop Entry]
Type=Application
Name=Tallyhour
Comment={{comment}}
Exec=tallyhour
Icon=tallyhour
Terminal=false
Categories=Office;ProjectManagement;
Keywords=time;tracker;timer;hours;timesheet;salary;
StartupWMClass=tallyhour
```

- [ ] **Step 4: Fill the `bundle` block** in `tauri.conf.json`. Keep `active`, `targets` and `icon` as they are. Add:

```json
"publisher": "Tallyhour contributors",
"copyright": "Copyright (c) 2026 Tallyhour contributors",
"category": "Productivity",
"shortDescription": "Time tracker for monthly salary reports",
"longDescription": "Tallyhour tracks your working hours against projects and turns each month into a salary statement: required hours, hours worked, extra or missing hours, and the salary. All data stays in a local SQLite file.",
"resources": { "…": "the five entries of RESOURCES, verbatim" },
"linux": { "deb": { "depends": ["libwebkit2gtk-4.1-0", "libayatana-appindicator3-1"], "desktopTemplate": "bundle/tallyhour.desktop" } },
"macOS": { "minimumSystemVersion": "13.0", "signingIdentity": "-" }
```

- [ ] **Step 5: Check it.** Run `pnpm check:bundle`. Expected: `Bundle configuration OK`. Then run `desktop-file-validate` on a copy of the template with `{{comment}}` replaced by text. Expected: no output.
- [ ] **Step 6: Check that the app crate still builds the context** with the new resources. `free -m` (at least 3 GB available), then `cargo test -p tallyhour --test app_paths -- --test-threads=1`. Expected: PASS. `tauri-build` copies the resources, so a wrong path fails here.
- [ ] **Step 7: Commit.** `git add scripts/make-icons.sh src-tauri/bundle src-tauri/tauri.conf.json src-tauri/icons package.json && git commit -m "build: bundle metadata, licenses as resources, icons from one source"`

---

### Task 3: Version check and CHANGELOG

**Files:**
- Create: `scripts/constants/version.mjs`, `scripts/version/VersionCheck.mjs`, `scripts/check-version.mjs`, `scripts/__tests__/support/VersionFixture.mjs`, `scripts/__tests__/version-check.test.mjs`, `CHANGELOG.md`
- Modify: `package.json` (`"check:version": "node scripts/check-version.mjs"`)

**Interfaces:**
- Produces:
  - `class VersionCheck { constructor(rootDir: string); run(tag?: string): string[] }`.
    - The reference version is `package.json`'s `version`.
    - `src-tauri/tauri.conf.json`'s `version` must match it.
    - So must the `version =` line inside `[package]` in `src-tauri/Cargo.toml`. Read only the `[package]` table, up to the next `[` header.
    - `CHANGELOG.md` must have a line starting with `## [<version>]`.
    - With a tag, the tag must match `^v\d+\.\d+\.\d+$` and equal `v<version>`.
  - `scripts/check-version.mjs [--tag <tag>]` prints `FAIL: …` lines and exits 1, or prints `Version 0.1.0 OK`. The release workflow uses `--tag`.
  - `class VersionFixture { constructor(version = "0.1.0"); set(file: "tauri" | "cargo" | "changelog", value: string): this; build(): string }`. `set` writes that file with the given version, or for `changelog`, with the given heading.

- [ ] **Step 1: Write the failing tests.** Exact messages:

```js
test("all files agree", () => assert.deepEqual(new VersionCheck(new VersionFixture().build()).run(), []));
test("tauri.conf differs", () => {
  const dir = new VersionFixture().set("tauri", "0.1.1").build();
  assert.deepEqual(new VersionCheck(dir).run(), ["src-tauri/tauri.conf.json has 0.1.1, package.json has 0.1.0"]);
});
test("Cargo.toml differs, dependency versions ignored", () => {
  const dir = new VersionFixture().set("cargo", "0.2.0").build(); // fixture also has a [dependencies] line with version = "9.9.9"
  assert.deepEqual(new VersionCheck(dir).run(), ["src-tauri/Cargo.toml has 0.2.0, package.json has 0.1.0"]);
});
test("no changelog section", () => {
  const dir = new VersionFixture().set("changelog", "## [0.0.9] - 2026-11-01").build();
  assert.deepEqual(new VersionCheck(dir).run(), ["CHANGELOG.md has no ## [0.1.0] section"]);
});
test("matching tag", () => assert.deepEqual(new VersionCheck(new VersionFixture().build()).run("v0.1.0"), []));
test("other tag", () => {
  assert.deepEqual(new VersionCheck(new VersionFixture().build()).run("v0.2.0"), [
    "tag v0.2.0 does not match version 0.1.0",
  ]);
});
test("tag without v", () => {
  assert.deepEqual(new VersionCheck(new VersionFixture().build()).run("0.1.0"), ["tag 0.1.0 must look like vX.Y.Z"]);
});
```

- [ ] **Step 2: Run and see them fail.** `node --test scripts/__tests__/version-check.test.mjs`. Expected: FAIL, because the module cannot be found.
- [ ] **Step 3: Implement** the constants (the three relative paths and `CHANGELOG.md`), `VersionFixture`, `VersionCheck` and the CLI.
- [ ] **Step 4: Run and see them pass.** Same command. Expected: all pass.
- [ ] **Step 5: Write `CHANGELOG.md`** in Keep a Changelog form.
  - Intro: one line linking keepachangelog.com and semver.org.
  - Heading: `## [0.1.0] - Unreleased`.
  - `### Added`: one bullet per shipped area:
    - time tracking (timer, manual entries, continue, edit);
    - calendar week view;
    - projects and tags;
    - pay settings with month overrides;
    - Summary, Detailed and Weekly reports;
    - PDF, Excel, CSV and JSON exports;
    - the top-bar and menu-bar timer, the idle prompt and reminders;
    - Clockify import, backup and restore;
    - the installers for Ubuntu (`.deb`, `.AppImage`) and macOS (`.dmg`).
- [ ] **Step 6: Run the check on the real repo.** `pnpm check:version`, then `node scripts/check-version.mjs --tag v0.1.0`. Expected: `Version 0.1.0 OK` both times. Then `node scripts/check-version.mjs --tag v0.1.1`. Expected: exit 1 with `FAIL: tag v0.1.1 does not match version 0.1.0`.
- [ ] **Step 7: Format and commit.** `pnpm exec prettier --write scripts CHANGELOG.md package.json`, then `git add … && git commit -m "build: version check and changelog for 0.1.0"`.

---

### Task 4: Package inspection scripts

**Files:**
- Create: `scripts/inspect-licenses.sh`, `scripts/inspect-deb.sh`, `scripts/inspect-appimage.sh`

**Interfaces:**
- Consumes: `bundle.resources` in `src-tauri/tauri.conf.json` (Task 2). This is the **single source** of the expected license names.
- Produces (all run from the repo root):
  - `scripts/inspect-licenses.sh <dir>`:
    - reads the resource targets with one `node -e` line over `src-tauri/tauri.conf.json`;
    - for each target `licenses/<name>`, requires a file matching `find <dir> -path "*/licenses/<name>"`;
    - requires each `*-OFL.txt` to contain `SIL Open Font License`;
    - prints `Licenses OK (5 files)`.
  - `scripts/inspect-deb.sh <deb>` requires:
    - `dpkg-deb -f <deb> Package` = `tallyhour`;
    - `Depends` to contain `libayatana-appindicator3-1` and `libwebkit2gtk-4.1-0`;
    - after `dpkg-deb -x` into a temp dir:
      - `usr/bin/tallyhour` is executable;
      - there is exactly one `usr/share/applications/*.desktop`, and it has `Exec=tallyhour`, `Icon=tallyhour` and `StartupWMClass=tallyhour`;
      - `desktop-file-validate` passes on it, when that tool is installed;
      - at least one `usr/share/icons/hicolor/*/apps/tallyhour.png` exists;
      - `inspect-licenses.sh` passes on the temp dir.
    - It prints `deb OK: <file name>`.
  - `scripts/inspect-appimage.sh <AppImage>` runs `chmod +x`, then runs `"<abs path>" --appimage-extract` inside a temp dir, then runs `inspect-licenses.sh` on `squashfs-root`. It prints `AppImage OK: <file name>`.

- [ ] **Step 1: Write `inspect-licenses.sh`** to the interface.
- [ ] **Step 2: Check that it fails on an empty tree.** `bash scripts/inspect-licenses.sh "$(mktemp -d)"; echo "exit $?"`. Expected: five `FAIL: missing licenses/<name>` lines, then `exit 1`.
- [ ] **Step 3: Check that it passes on a filled tree.** Make a temp dir with `usr/lib/Tallyhour/licenses/`, copy the five sources into it under their target names, and run the script. Expected: `Licenses OK (5 files)`, exit 0. Then replace one OFL file with `x`. Expected: `FAIL: licenses/Inter-OFL.txt is not the OFL text`, exit 1.
- [ ] **Step 4: Write `inspect-deb.sh` and `inspect-appimage.sh`** to the interface. Run each with no argument. Expected: the usage line and exit 1. Task 8 checks them on a real `.deb`, and the release workflow on the AppImage.
- [ ] **Step 5: Commit.** `git add scripts/inspect-*.sh && git commit -m "build: package inspection scripts"`

---

### Task 5: Shared setup action and the CI workflow

**Files:**
- Create: `.github/actions/setup-build/action.yml`
- Modify: `.github/workflows/ci.yml` (rewrite)

**Interfaces:**
- Consumes: the `pnpm` scripts `lint`, `lint:rust`, `test`, `types:check`, `check:bundle`, `check:version` and `test:scripts`.
- Produces: `./.github/actions/setup-build`, with no inputs. Task 6 uses it.

- [ ] **Step 1: Write the composite action.** Every `run` step has `shell: bash`. The steps, in order:
  1. Only when `runner.os == 'Linux'`: `sudo apt-get update`, then `sudo apt-get install -y libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev patchelf`. These are the Tauri v2 Linux prerequisites the current CI already uses, plus `patchelf` for the AppImage; *verify at execution* against the Tauri prerequisites page.
  2. `rustup toolchain install`. With no arguments it reads `rust-toolchain.toml` (rustup 1.28 or later; *verify at execution*, and fall back to `rustup show`).
  3. `Swatinem/rust-cache@v2`.
  4. `pnpm/action-setup@v4`. It reads `packageManager`, so it needs no `version` input.
  5. `actions/setup-node@v4` with `node-version: 23.6.0` and `cache: pnpm`.
  6. `pnpm install --frozen-lockfile`.
- [ ] **Step 2: Rewrite `ci.yml`:**
  - triggers: `on: push: branches: [main]` and `pull_request`;
  - `permissions: contents: read`;
  - `concurrency: { group: ci-${{ github.ref }}, cancel-in-progress: true }`.

  Each job starts with `actions/checkout@v4`, `./.github/actions/setup-build` and `pnpm vite build`. Then:

  | Job id (name) | Runner | Steps after setup |
  |---|---|---|
  | `rust-lint` (Rust lint) | `ubuntu-24.04` | `pnpm lint:rust` |
  | `rust-test` (Rust tests) | `ubuntu-24.04` | `cargo test -p tallyhour-core -- --test-threads=1`, then the same for `tallyhour-store`, `tallyhour-export` and `tallyhour`, as four named steps |
  | `ui` (UI lint, tests and release config) | `ubuntu-24.04` | `pnpm lint`, `pnpm test`, `pnpm types:check`, `pnpm check:bundle`, `pnpm check:version`, `pnpm test:scripts` |
  | `macos-clippy` (macOS clippy) | `macos-15` | `cargo clippy --workspace --all-targets -- -D warnings` |

  Every `uses:` line gets the pin rule from the Global Constraints.
- [ ] **Step 3: Check the files and the cheap commands.** Run `pnpm exec prettier --write .github && pnpm exec prettier --check .github`. Expected: clean, which also proves the YAML parses. Then run `pnpm check:bundle`, `pnpm check:version`, and `node --test scripts/__tests__/bundle-config.test.mjs`. Expected: all pass. **Do not push.** CI runs when the owner pushes (owner check 2).
- [ ] **Step 4: Commit.** `git add .github && git commit -m "ci: shared setup action; per-crate tests, release config checks, macOS clippy"`

---

### Task 6: Release workflow

**Files:**
- Create: `.github/workflows/release.yml`

**Interfaces:**
- Consumes: `setup-build` (Task 5), `check-version.mjs --tag` (Task 3), and the inspect scripts (Task 4).

- [ ] **Step 1: Write `release.yml`:**
  - triggers: `on: push: tags: ["v*.*.*"]`;
  - `permissions: contents: write`;
  - `concurrency: { group: release-${{ github.ref }}, cancel-in-progress: false }`.

  Jobs:
  1. **`version`** ("Tag matches the app version"), on `ubuntu-24.04`. It runs checkout, then `actions/setup-node@v4` with `node-version: 23.6.0`, then `node scripts/check-version.mjs --tag "${{ github.ref_name }}"`. It needs no install, because `VersionCheck` uses only `node:` modules.
  2. **`build`** (`needs: version`, `fail-fast: false`, `name: ${{ matrix.name }}`). Matrix `include`:

     | name | os | target | args |
     |---|---|---|---|
     | Linux x86_64 | `ubuntu-24.04` | `""` | `--bundles deb,appimage` |
     | macOS Apple Silicon | `macos-15` | `aarch64-apple-darwin` | `--target aarch64-apple-darwin --bundles dmg` |
     | macOS Intel | `macos-15` | `x86_64-apple-darwin` | `--target x86_64-apple-darwin --bundles dmg` |

     Steps:
     1. checkout, then `./.github/actions/setup-build`;
     2. if `matrix.target != ''`: `rustup target add ${{ matrix.target }}`;
     3. `tauri-apps/tauri-action@v0`, with `env: GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}` and these inputs (*verify the input names at execution*):
        - `tagName: ${{ github.ref_name }}`
        - `releaseName: Tallyhour ${{ github.ref_name }}`
        - `releaseDraft: true`
        - `prerelease: false`
        - `tauriScript: pnpm tauri`
        - `args: ${{ matrix.args }}`
        - `releaseBody`, exactly:
          `Installers for Ubuntu (.deb and .AppImage, x86_64) and macOS (.dmg: aarch64 for Apple Silicon, x64 for Intel). The macOS builds are not signed by Apple; see "Install" in the README to open them. Changes: see CHANGELOG.md.`
     4. "Check the Linux packages", if `runner.os == 'Linux'`: `bash scripts/inspect-deb.sh target/release/bundle/deb/*.deb`, then `bash scripts/inspect-appimage.sh target/release/bundle/appimage/*.AppImage`;
     5. "Check the macOS app", if `runner.os == 'macOS'`: `bash scripts/inspect-licenses.sh "target/${{ matrix.target }}/release/bundle/macos/Tallyhour.app"`.

  Add a top-of-file comment (2 lines): the release is a draft; a red check means do not publish it.
- [ ] **Step 2: Check the file.** `pnpm exec prettier --write .github/workflows/release.yml && pnpm exec prettier --check .github`. Expected: clean. Then, by eye, check each `run:` path against the files from Tasks 3 and 4, and the bundle output paths against the workspace `target/` at the repo root.
- [ ] **Step 3: Commit.** `git add .github/workflows/release.yml && git commit -m "ci: draft release on version tags with package checks"`

---

### Task 7: README for users, and real screenshots

**Files:**
- Modify: `README.md` (rewrite), `docs/images/preview-reports-dark.png`, `docs/images/preview-tracker-dark.png`
- Create: `docs/images/preview-calendar-dark.png`

**Interfaces:**
- Consumes: the package names from Task 2 (`tallyhour`, `Tallyhour_<v>_amd64.deb`, `Tallyhour_<v>_amd64.AppImage`, `Tallyhour_<v>_aarch64.dmg`, `Tallyhour_<v>_x64.dmg`; owner check 3 confirms the real names) and the data paths from the Global Constraints.

- [ ] **Step 1: Capture the screenshots.**
  1. Start `pnpm vite:mock` in the background.
  2. With chrome-devtools, open `http://localhost:1430` at 1440×900 in the dark theme.
  3. Capture Reports (this month, Summary tab), Time tracker (seed timer running) and Calendar (this week) to the three files above.
  4. `list_network_requests`: nothing leaves `localhost`.
  5. Stop the dev server.
- [ ] **Step 2: Rewrite `README.md`** in this order. Keep the existing "intro", "Features" and "How the salary is calculated" text. Remove the "Status" note and the "Roadmap".
  1. **Title and intro** (as now). Then the Reports image, and a `<details>` block holding the tracker and calendar images.
  2. **Features** (as now).
  3. **Install.** Link `[latest release](../../releases/latest)`.
     - Ubuntu 24.04+: `sudo apt install ./Tallyhour_<version>_amd64.deb`. apt installs the tray library too. Or the AppImage: `chmod +x Tallyhour_<version>_amd64.AppImage` and run it.
     - macOS 13+: pick `aarch64` for Apple Silicon or `x64` for Intel, open the `.dmg`, and drag Tallyhour to Applications. Then this exact copy:
       > Tallyhour is not signed by Apple, so macOS blocks it the first time. Open **System Settings → Privacy & Security**, scroll to **Security**, and click **Open Anyway** next to the Tallyhour message, then confirm. On macOS 13 and 14 you can instead Control-click Tallyhour in Applications and choose **Open**. If macOS says the app "is damaged", run `xattr -dr com.apple.quarantine /Applications/Tallyhour.app` in Terminal and open it again.
     - Uninstall: `sudo apt remove tallyhour`, or delete the AppImage or the app. Uninstalling leaves your data in place.
  4. **The top bar on GNOME.** Exact copy:
     > On Ubuntu the running timer appears in the top bar through the AppIndicator extension ("Ubuntu AppIndicators"), which Ubuntu turns on by default. On other GNOME desktops, install and enable the "AppIndicator and KStatusNotifierItem Support" extension. Without it there is no top-bar icon: closing the window still keeps the timer running, and opening Tallyhour again brings the window back.
  5. **Getting started.** Five numbered steps:
     1. Settings → pay (salary or rate, currency, required hours);
     2. Projects;
     3. start the timer, or add time in the tracker or the calendar;
     4. at month end, Reports → this month;
     5. Export → PDF.
  6. **How the salary is calculated** (as now).
  7. **Your data and privacy.**
     - The two data paths.
     - Settings → Data has backup (JSON), restore (with a safety copy written next to the database first), and Clockify import.
     - Privacy, exact copy:
       > Tallyhour has no account, no server, no telemetry and no updater. It makes no network calls. Your hours and pay settings never leave your computer unless you export or back them up yourself.
  8. **Building from source.**
     - Prerequisites: Rust through rustup (the version is pinned in `rust-toolchain.toml`), Node 23.6+, and pnpm 11 (`corepack enable`).
     - On Ubuntu: `sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev build-essential`.
     - Then: `pnpm install`, `pnpm tauri dev`, and `pnpm tauri build --bundles deb` (or `--bundles dmg` on macOS).
     - Tests, one file at a time: `cargo test -p tallyhour-core --test pay -- --test-threads=1` and `npx vitest run --config ui/vite.config.ts <file> --no-file-parallelism`.
     - Lint: `pnpm lint`, `pnpm lint:rust`.
     - `pnpm check:bundle` and `pnpm check:version`.
  9. **Project layout.** The tree with:
     - `crates/tallyhour-core`, `tallyhour-store`, `tallyhour-export`;
     - `src-tauri/` (the app shell, commands and tray);
     - `ui/` (Svelte);
     - `scripts/` (release checks);
     - `docs/`.
  10. **Credits.**
      - PDF exports embed Noto Sans.
      - The interface uses Inter, JetBrains Mono and Space Grotesk.
      - All four are under the SIL Open Font License 1.1. Their license texts ship in every package under `licenses/`, and the source copies are in `crates/tallyhour-export/assets/fonts/OFL.txt` and the `@fontsource` packages.
  11. **Changelog**: link `CHANGELOG.md`. **License**: MIT, link `LICENSE`.
- [ ] **Step 3: Check the README.**
  - `pnpm exec prettier --write README.md && pnpm exec prettier --check README.md`;
  - `grep -n -i -E "amir|alemohammad|@gmail|@users.noreply" README.md CHANGELOG.md src-tauri/tauri.conf.json .github -r`. Expected: no output;
  - every `docs/images/…` path the README uses exists: `grep -o "docs/images/[a-z-]*\.png" README.md | xargs ls`.
- [ ] **Step 4: Commit.** `git add README.md docs/images && git commit -m "docs: README for install, usage, privacy and building; real screenshots"`

---

### Task 8: One local `.deb`, its inspection, and final checks

**Files:**
- Modify: only what the inspection shows is wrong, in Task 2 files.

- [ ] **Step 1: Check memory.** `free -m`. Stop and report if less than 3 GB is available. Nothing else heavy runs during the build.
- [ ] **Step 2: Build the one debug `.deb`.** `pnpm tauri build --debug --bundles deb`. `.cargo/config.toml` keeps `jobs = 2`. Expected: `target/debug/bundle/deb/Tallyhour_0.1.0_amd64.deb` exists.
- [ ] **Step 3: Inspect it.**
  1. `bash scripts/inspect-deb.sh target/debug/bundle/deb/Tallyhour_0.1.0_amd64.deb`. Expected: `Licenses OK (5 files)` and `deb OK: Tallyhour_0.1.0_amd64.deb`.
  2. For the ledger: `dpkg-deb -f <deb> Package Version Depends Maintainer` and `dpkg-deb -c <deb> | grep -E "licenses/|\.desktop|apps/tallyhour.png"`.
  3. Expected: `Depends` names both libraries.
  4. If `Maintainer` shows anything personal, add `"authors": ["Tallyhour contributors"]` to `src-tauri/Cargo.toml` `[package]`, rebuild once, and re-inspect.
  5. Do **not** install the package. Installing is owner check 4.
- [ ] **Step 4: Run the final checks, one at a time.** `pnpm lint`, `pnpm lint:rust`, `pnpm check:bundle`, `pnpm check:version`, `node --test scripts/__tests__/bundle-config.test.mjs`, `node --test scripts/__tests__/version-check.test.mjs`. Expected: all clean. No whole Rust or UI suites locally.
- [ ] **Step 5: Commit** any fixes: `git commit -am "build: fixes from the local deb inspection"`. Leave `target/` untracked. **No push, no tag.**
- [ ] **Step 6: Add the owner checks below to the ledger** with their status, including every action still on a major tag.

---

## Owner manual checks (cannot be automated here; list them in the run's final summary)

1. **Action pins.**
   - Replace every `# verify at execution` major tag with the newest exact release, or a commit SHA, of `actions/checkout`, `actions/setup-node`, `pnpm/action-setup`, `Swatinem/rust-cache` and `tauri-apps/tauri-action`.
   - Confirm that the `ubuntu-24.04` and `macos-15` runners exist.
   - Confirm the `tauri-action` input names.
   - Confirm that `rustup toolchain install` reads `rust-toolchain.toml`.
2. **First CI run.** Push the branch (the repo is still private) and open a PR. All four jobs pass.
   - `macos-clippy` is the first compile of the macOS-only code from plan 7.
   - Private-repo macOS minutes count 10×. If that is too costly, limit `macos-clippy` to `pull_request` only.
3. **First release.**
   1. Put today's date in `CHANGELOG.md` (`## [0.1.0] - YYYY-MM-DD`) and merge.
   2. Tag `v0.1.0` and push the tag.
   3. The `version` job passes, and all three builds pass with their package checks green.
   4. The draft release has `.deb`, `.AppImage`, `…_aarch64.dmg` and `…_x64.dmg`.
   5. If the file names differ from the README, fix the README.
   6. Publish the draft.
   7. As a negative test, pushing a tag that does not match the version (for example `v0.1.1` without bumping the version) fails at `version`. Delete that tag afterwards.
4. **`.deb` on Ubuntu 24.04 GNOME**, on X11 and on Wayland:
   - `sudo apt install ./Tallyhour_0.1.0_amd64.deb` pulls in `libayatana-appindicator3-1` if it is missing;
   - the app grid shows the Tallyhour icon, and the running window groups under it in the dock. If it does not, read the window's class (`xprop WM_CLASS` on X11; Looking Glass `lg` → Windows on Wayland), set `StartupWMClass` and `DESKTOP_LINES` to it, and rebuild;
   - the tray works;
   - `dpkg -L tallyhour | grep licenses` lists five files.
5. **AppImage on Ubuntu 24.04:**
   - `chmod +x` and run it. The tray and notifications work.
   - If it fails with a FUSE or `libfuse.so.2` error, add `sudo apt install libfuse2t64` to the README's AppImage line. The Tauri 2.13 bundler is meant to remove that need.
6. **macOS 13+, Apple Silicon and Intel:**
   - follow the README's unsigned-app steps word for word on each `.dmg`, and fix the copy if macOS 15 or later behaves differently;
   - confirm that ad-hoc signing (D5) gives "cannot verify the developer" and not "damaged";
   - `Tallyhour.app/Contents/Resources/licenses/` holds five files;
   - the data lands in `~/Library/Application Support/tallyhour/`.
7. **Signing and notarization (not in the 0.1.0 spec, which says unsigned).** To sign later, you need an Apple Developer ID. Add these repo secrets: `APPLE_CERTIFICATE` (base64 .p12), `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD` (app-specific) and `APPLE_TEAM_ID`. Pass them as `env` to `tauri-action`, drop `signingIdentity: "-"`, and shorten the README's macOS steps.
8. **Third-party notices (D15).** Before the repo goes public, decide whether the packages should also carry a THIRD_PARTY_NOTICES file for the MIT and Apache crates and npm packages. Dropify's `scripts/notices/` can be ported.
9. **Making the repo public.**
   - Check that the README renders on GitHub, that `../../releases/latest` resolves, and that the images load.
   - Commit metadata (author name and email) is public once the repo is. Check `git log --format='%an %ae' | sort -u` is acceptable before switching visibility in Settings → General.
10. **Vanilla GNOME without the AppIndicator extension** (plan 7 check 9). Confirm the README's top-bar note: no icon, closing hides the window, and relaunching shows it.

## Self-review

1. **Spec coverage:**
   - §14 tags `vX.Y.Z` build and publish: Task 6. Publishing is a draft that the owner publishes (D3), because the owner forbids publishing from the run.
   - §14 `.deb` and `.AppImage` x86_64: Tasks 2, 6 and 8.
   - §14 `.dmg` for Apple Silicon and Intel, unsigned, with README help: Tasks 2 (D5, D6), 6 and 7.
   - §14 pushes and PRs run lint and tests: Task 5 (D7, D9).
   - §14 README covers what it does, screenshots, install, build from source and where data lives: Task 7. §1 public repo: owner check 9.
   - §3 platforms (minimum macOS 13.0) and data paths: Tasks 2 and 7. §3 offline means no updater: D1, and the README privacy copy.
   - §3 clean code: the script layout in the Global Constraints. §3 MIT: the `licenses/LICENSE` resource and the README.
   - §11 CI runs the suites, locally one file at a time: Task 5 and every run step.
   - §12 Linux AppIndicator: Tasks 2 and 4 (`Depends`) and the README note (Task 7).
   - Run-note follow-ups: OFL in every package (D2, Tasks 2, 4, 6 and 8), the `.deb` dependency (Tasks 1, 2, 4 and 8), the README tray note (Task 7), and the existing dark previews and Credits, kept and refreshed (D13, Task 7).
2. **Step scan:**
   - Every script has its signature or arguments, its exact messages and its output line.
   - The config values, the desktop template, the workflow triggers, jobs, matrix and the release body are written out.
   - Commands carry their expected output.
   - Unverifiable versions are named and marked.
3. **Type consistency:**
   - `BundleConfigChecker(tauriDir).run(): string[]` and `VersionCheck(rootDir).run(tag?)` are used by their CLIs (Tasks 1 and 3) and by CI and release (Tasks 5 and 6).
   - The `RESOURCES` targets (Task 1) equal the Task 2 config, which `inspect-licenses.sh` reads (Task 4).
   - The `licenses/` names match in the README (Task 7).
   - The `pnpm` script names `check:bundle`, `check:version`, `test:scripts` and `icons` match across Tasks 1, 2, 3, 5 and 7.
   - The bundle paths (`target/{debug,release}/bundle/…`, `target/<triple>/release/bundle/macos/Tallyhour.app`) are the same in Tasks 6 and 8.
4. **Review Focus:** item 1 → Tasks 1, 4 and 8; item 2 → Tasks 3 and 6; item 3 → Tasks 1, 4, 6 and 8; item 4 → Task 7 and owner check 6; item 5 → Tasks 1, 4 and 8, and owner check 4.
5. **Proportion:**
   - The code blocks are the test assertions, one desktop file and one JSON fragment.
   - The workflows are given as tables and step lists, not as full YAML.
   - The script bodies are left to the implementer.
