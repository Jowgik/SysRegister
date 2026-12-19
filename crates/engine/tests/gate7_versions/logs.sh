#!/bin/bash
# Writes docs/runs/2026-11-18/gate7-versions-<bar>.log from the saved run logs: the lines of each bar, with the Error line of a failed check.
# Usage: crates/engine/tests/gate7_versions/logs.sh <dir with gate7-versions-run.log>
set -u
cd "$(dirname "$0")/../../../.." || exit 1
dir=docs/runs/2026-11-18
run=$dir/gate7-versions-run.log
for bar in immutable deterministic ssot connected correct enforced atomic isolated concurrent audited compile_proof load private; do
  out=$dir/gate7-versions-$bar.log
  {
    echo "# gate 7 versions and mods, bar: $bar, from gate7-versions-run.log (one run of each test)"
    grep -F -e "[${bar}_i" -e "::${bar}_i" "$run"
    case $bar in
      correct) grep -F -e "i3_every_class" "$run"; grep -F -e "the refusal records its cause" -e "the engine's source uses" -e "Shifts" -e "one pair in two nodes" -e "one set in two nodes" "$run" | grep -F "Error:" ;;
      compile_proof) ;;
      connected) grep -F "Error:" "$run" | grep -F "no wall has" ;;
      private) grep -F "Error:" "$run" | grep -F "no ciphertext" ;;
    esac
    case $bar in
      immutable|connected|enforced|atomic|isolated|concurrent|audited|private) echo "[${bar}_i3] fail: no test. No engine path carries a unit's mod (finding 4) and no block exists to contain a unit (finding 5): there is no row, act, refusal, trigger or race of a mod for this bar to check. See gate7-versions.md, item 3." ;;
    esac
  } > "$out"
done
