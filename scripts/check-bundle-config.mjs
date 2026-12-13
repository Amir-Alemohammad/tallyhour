import { fileURLToPath } from "node:url";
import { BundleConfigChecker } from "./bundle/BundleConfigChecker.mjs";

const tauriDir = fileURLToPath(new URL("../src-tauri", import.meta.url));
const failures = new BundleConfigChecker(tauriDir).run();

if (failures.length > 0) {
  failures.forEach((message) => console.error(`FAIL: ${message}`));
  process.exit(1);
}
console.log("Bundle configuration OK");
