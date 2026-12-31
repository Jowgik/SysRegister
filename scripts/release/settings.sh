#!/usr/bin/env bash
# settings.sh: the names of the settings a program reads, taken from its Rust source, and those a settings template holds, so the two
# are held equal. Sourced by package.sh for every template of a package, and by tests/selfhost/test.sh for the engine's own; run from the
# repository's root, where the paths below are.

# The names in the program's source are the lines of the form `Self::Name => "NAME",`, and the two that name a constant are the
# database settings of crates/control/src/servers/mod.rs.
names_in_source() {
  # Reads the names a file's Setting::name match returns. An arm that returns another setting's name
  # (`OtherSetting::Variant.name()`) is resolved through the Setting::name matches of the crates.
  python3 -I - "$1" <<'NAMES'
import sys
from pathlib import Path
files = [Path("crates/control/src/config/mod.rs"), Path("crates/control/src/backup/settings.rs"),
         Path("crates/serve/src/setting.rs"), Path("crates/serve/src/sealing/mod.rs"),
         Path("crates/plane/src/settings/mod.rs"), Path("crates/sealer/src/s3/settings.rs"),
         Path("crates/sealer/src/s3/credential_name.rs")]
def literal_arms(path):
    out = {}
    for line in path.read_text().splitlines():
        if "Self::" in line and "=> \"" in line:
            variant = line.split("Self::", 1)[1].split(" =>", 1)[0].strip()
            out[variant] = line.split("=> \"", 1)[1].split("\"", 1)[0]
    return out
all_literals = {}
for f in files:
    if f.exists():
        all_literals.update(literal_arms(f))
names = []
for line in Path(sys.argv[1]).read_text().splitlines():
    if "Self::" not in line or "=>" not in line:
        continue
    if "=> \"" in line:
        names.append(line.split("=> \"", 1)[1].split("\"", 1)[0])
    elif ".name()" in line and "::" in line.split("=>", 1)[1]:
        variant = line.split("=>", 1)[1].split("::", 1)[1].split(".name()", 1)[0].strip()
        if variant in all_literals:
            names.append(all_literals[variant])
for name in names:
    print(name)
NAMES
}

# The settings the template $1 asks a value for; an optional one is commented out and is not among them.
names_in_template() {
  local name _value file=$1
  while IFS='=' read -r name _value; do
    case "$name" in ''|'#'*) continue ;; esac
    printf '%s\n' "$name"
  done < "$file"
}

# Whether scripts/release/config/engine.env.template holds exactly the settings the front and the sealer read. The two read different
# names from the one file. Left out of it: SREG_DATABASE_LIMIT, which a product's host writes from the plan's terms
# (crates/control/src/instance/start.rs), and the optional SREG_PRODUCT_DIR, SREG_SANDBOX_REQUESTS_A_SECOND, SREG_LIVE_REQUESTS_A_SECOND
# and HEAD_STORE_CA_FILE, which are commented out of it.
engine_template_held() {
  local expected
  expected=$( { names_in_source crates/serve/src/setting.rs | grep -vF -e 'SREG_DATABASE_LIMIT' -e 'SREG_PRODUCT_DIR' \
      -e 'SREG_SANDBOX_REQUESTS_A_SECOND' -e 'SREG_LIVE_REQUESTS_A_SECOND'
    names_in_source crates/serve/src/sealing/mod.rs
    names_in_source crates/sealer/src/s3/settings.rs | grep -vF 'HEAD_STORE_CA_FILE'; } | sort -u )
  [ "$expected" = "$(names_in_template scripts/release/config/engine.env.template | sort -u)" ]
}
