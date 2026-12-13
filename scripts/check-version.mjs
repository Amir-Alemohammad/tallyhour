import { fileURLToPath } from "node:url";
import { VersionCheck } from "./version/VersionCheck.mjs";

const rootDir = fileURLToPath(new URL("..", import.meta.url));
const args = process.argv.slice(2);
const tagFlag = args.indexOf("--tag");
const tag = tagFlag === -1 ? undefined : args[tagFlag + 1];

if (tagFlag !== -1 && tag === undefined) {
  console.error("usage: check-version.mjs [--tag <tag>]");
  process.exit(1);
}

const check = new VersionCheck(rootDir);
const failures = check.run(tag);
if (failures.length > 0) {
  failures.forEach((message) => console.error(`FAIL: ${message}`));
  process.exit(1);
}
console.log(`Version ${check.version} OK`);
