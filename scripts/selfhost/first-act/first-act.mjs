// The first act on an engine of your own, through the TypeScript SDK: the definitions deployed, a note started and published, and the step
// back to draft, which the definitions do not declare, refused JG1250 and read back from the record.
//   SREG_URL=http://127.0.0.1:7410 SREG_DEPLOY_KEY=sreg_secret_... SREG_SECRET_KEY=sreg_secret_... node first-act.mjs sandbox
// SREG_DEPLOY_KEY is the environment's deploy key and SREG_SECRET_KEY its read-write key: neither role does the other's work.
import { readFileSync } from "node:fs";
import { sreg, SregRefusal } from "@sysregister/sdk";

function stop(why) {
  console.error("first-act: " + why);
  process.exit(1);
}

const environment = process.argv[2];
if (environment !== "sandbox" && environment !== "production") stop("name the keys' environment, sandbox or production");
const { SREG_URL: url, SREG_DEPLOY_KEY: deployKey, SREG_SECRET_KEY: secretKey } = process.env;
if (!url || !deployKey || !secretKey) stop("SREG_URL, SREG_DEPLOY_KEY and SREG_SECRET_KEY are needed");

const definitions = readFileSync(new URL("definitions.json", import.meta.url), "utf8");
const deployed = await sreg({ url, secretKey: deployKey, definitions }).deploy(definitions, environment, "the first act's definitions");
if (deployed.case !== "done") stop("the deploy ended " + deployed.case);

const db = sreg({ url, secretKey, definitions });
const notes = db.kind("Note");
const note = await notes.start({ status: "draft" });
await notes.change(note.unit, { status: "published" });
console.log(`typescript ${environment}: applied, note ${note.unit}`);

let refusal = null;
try {
  await notes.change(note.unit, { status: "draft" });
} catch (failure) {
  if (!(failure instanceof SregRefusal) || failure.came.case !== "refused") throw failure;
  refusal = failure;
}
if (refusal === null) stop("the step back to draft was applied");
if (refusal.code !== "JG1250") stop("the step back was refused " + refusal.code + ", not JG1250");
const kept = await db.outcome(refusal.came.transaction);
if (kept.outcome !== "refused" || kept.code !== "JG1250") stop("the record does not hold the refusal");
console.log(`typescript ${environment}: refused JG1250, kept as ${refusal.came.transaction}`);
