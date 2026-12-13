export const PRODUCT_NAME = "Tallyhour";
export const IDENTIFIER = "app.tallyhour.Tallyhour";
export const TARGETS = ["deb", "appimage", "dmg"];
export const DEB_DEPENDS = ["libwebkit2gtk-4.1-0", "libayatana-appindicator3-1"];
export const MACOS_MINIMUM = "13.0";
export const MACOS_SIGNING_IDENTITY = "-";
export const DESKTOP_TEMPLATE = "bundle/tallyhour.desktop";

// Keys are relative to src-tauri/.
export const RESOURCES = {
  "../LICENSE": "licenses/LICENSE",
  "../crates/tallyhour-export/assets/fonts/OFL.txt": "licenses/NotoSans-OFL.txt",
  "../node_modules/@fontsource/inter/LICENSE": "licenses/Inter-OFL.txt",
  "../node_modules/@fontsource/jetbrains-mono/LICENSE": "licenses/JetBrainsMono-OFL.txt",
  "../node_modules/@fontsource/space-grotesk/LICENSE": "licenses/SpaceGrotesk-OFL.txt",
};

export const ICON_SIZES = {
  "icons/32x32.png": 32,
  "icons/64x64.png": 64,
  "icons/128x128.png": 128,
  "icons/128x128@2x.png": 256,
  "icons/icon.png": 512,
};

export const ICON_FILES = [...Object.keys(ICON_SIZES), "icons/icon.icns", "icons/icon.ico"];

// Every line of the desktop template except `Comment={{comment}}`.
export const DESKTOP_LINES = [
  "[Desktop Entry]",
  "Type=Application",
  "Name=Tallyhour",
  "Exec=tallyhour",
  "Icon=tallyhour",
  "Terminal=false",
  "Categories=Office;ProjectManagement;",
  "Keywords=time;tracker;timer;hours;timesheet;salary;",
  "StartupWMClass=tallyhour",
];

export const PNG_SIGNATURE = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
export const COMMENT_LINE = "Comment={{comment}}";
