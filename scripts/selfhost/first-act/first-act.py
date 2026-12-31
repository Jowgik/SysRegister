"""The first act on an engine of your own, through the Python SDK: the definitions deployed, a note started and published, and the step back to
draft, which the definitions do not declare, refused JG1250 and read back from the record.

    SREG_URL=http://127.0.0.1:7410 SREG_DEPLOY_KEY=sreg_secret_... SREG_SECRET_KEY=sreg_secret_... python first-act.py sandbox

SREG_DEPLOY_KEY is the environment's deploy key and SREG_SECRET_KEY its read-write key: neither role does the other's work.
"""

import os
import sys
from pathlib import Path

import sysregister
from sysregister.developer import Done
from sysregister.errors import EngineRefused


def stop(why: str) -> None:
    sys.exit("first-act: " + why)


if sys.argv[1:] not in (["sandbox"], ["production"]):
    stop("name the keys' environment, sandbox or production")
environment = sys.argv[1]
url, deploy_key, secret_key = (os.environ[name] for name in ("SREG_URL", "SREG_DEPLOY_KEY", "SREG_SECRET_KEY"))

definitions = Path(__file__).with_name("definitions.json").read_text(encoding="utf-8")
deployed = sysregister.sreg(url, deploy_key, definitions=definitions).deploy(definitions, environment, "the first act's definitions")
if not isinstance(deployed, Done):
    stop("the deploy ended " + type(deployed).__name__)

db = sysregister.sreg(url, secret_key, definitions=definitions)
notes = db.kind("Note")
note = notes.start({"status": "draft"})
notes.change(note.unit, {"status": "published"})
print(f"python {environment}: applied, note {note.unit}")

try:
    notes.change(note.unit, {"status": "draft"})
except sysregister.SregRefusal as failure:
    if not isinstance(failure.came, EngineRefused):
        raise
    if failure.code != "JG1250":
        stop(f"the step back was refused {failure.code}, not JG1250")
    kept = db.outcome(failure.came.transaction)
    if kept.outcome != "refused" or kept.code != "JG1250":
        stop("the record does not hold the refusal")
    print(f"python {environment}: refused JG1250, kept as {failure.came.transaction}")
else:
    stop("the step back to draft was applied")
