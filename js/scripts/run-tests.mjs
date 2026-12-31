// Runs every test file of the TypeScript SDK (ADR 0005). The folder test/ is the one list: each test/<name>.test.ts is run as the
// dist/test/<name>.test.js that tsc writes for it, so a new test file runs with no second place to name it. The sources are read,
// not dist/, because tsc leaves the output of a deleted test there. One file runs at a time: the tests share one front.
import { spawnSync } from "node:child_process";
import { readdirSync } from "node:fs";
import { join } from "node:path";

const SOURCE = ".test.ts";
const sdk = join(import.meta.dirname, "..");
const files = readdirSync(join(sdk, "test"))
  .filter((name) => name.endsWith(SOURCE))
  .sort()
  .map((name) => join("dist", "test", `${name.slice(0, -SOURCE.length)}.test.js`));
if (files.length === 0) throw new Error("sdk/typescript/test holds no .test.ts file");

console.log(`== ${files.length} test files`);
const run = spawnSync(process.execPath, ["--test", "--test-concurrency=1", ...files], { cwd: sdk, stdio: "inherit" });
if (run.error) throw run.error;
process.exitCode = run.status === 0 ? 0 : 1;
