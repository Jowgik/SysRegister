#!/usr/bin/env bash
# Runs the self-host install as a developer would, and holds it to readiness checks 3 and 4 (design.md section 8): from a clean clone
# of HEAD, up.sh to a product, then one applied and one refused act through the TypeScript SDK and again through the Python SDK, in the
# sandbox and on the live wall. Between the two SDKs up.sh runs again, as an upgrade does, so the second meets what the first left:
# the same keys, walls and definitions. Then down.sh removes the containers and the volume, and the clone, the bucket and the folder go with the run.
#   tests/selfhost/test.sh [log file]
# It needs docker, cosign, git, curl, openssl, python3, the network and the image jowgik-minio:built (scripts/ci/minio.sh), which serves the
# bucket a self-hoster brings. It runs from a checkout of the public repository: the engine image is pulled, not built. No secret key
# reaches the log or the screen.
set -euo pipefail

root=$(git rev-parse --show-toplevel)
cd "$root"
[ -z "$(git status --porcelain)" ] || { echo "the checkout is not clean: the test clones HEAD, commit first"; exit 2; }
log=$(realpath -m "${1:-$root/target/selfhost-test.log}")
mkdir -p "$root/target" "$(dirname "$log")"
work=$(mktemp -d "$root/target/selfhost.XXXXXX")
engine="$work/engine"
home="$work/selfhost-test-$$"
heads="selfhost-test-heads-$$"
cleanup() {
  if [ -f "$home/port" ]; then bash "$engine/scripts/selfhost/down.sh" "$home" --delete-data; fi
  if docker container inspect "$heads" > /dev/null 2>&1; then docker rm -f -v "$heads" > /dev/null; fi
  rm -rf "$work"
  echo "== cleanup"
  df -h / | tail -1
  docker volume ls -f dangling=true
}
trap cleanup EXIT
exec > >(tee "$log") 2>&1

fail() { echo "selfhost test: $*" >&2; exit 1; }

echo "== settings: the template names exactly what the front and the sealer read"
. "$(dirname "${BASH_SOURCE[0]}")/../../scripts/release/settings.sh"
engine_template_held || fail "scripts/release/config/engine.env.template does not hold exactly the settings the front and the sealer read"

echo "== clone: $(git rev-parse HEAD)"
git clone -q --shared "$root" "$engine"
git -C "$engine" checkout -q --detach "$(git rev-parse HEAD)"

# Four free ports in a row, clear of an engine this machine may run already.
port=$(python3 -I -c '
import socket
for first in range(17410, 27410, 10):
    held = [socket.socket() for _ in range(4)]
    try:
        for at, each in enumerate(held):
            each.bind(("127.0.0.1", first + at))
    except OSError:
        continue
    finally:
        for each in held:
            each.close()
    print(first)
    break
')
[ -n "$port" ] || fail "no four free ports in a row"

# up.sh's words, its four keys left out of what is shown.
up() {
  local status=0
  bash "$engine/scripts/selfhost/up.sh" "$home" "$@" > "$work/up.log" 2>&1 || status=$?
  grep -vF 'sreg_secret_' "$work/up.log"
  [ "$status" -eq 0 ] || fail "up.sh exited $status"
}
key_of() {
  local line
  line=$(grep -F "  $1 key " "$work/up.log") || fail "up.sh showed no $1 key"
  printf '%s' "${line##* }"
}

echo "== bucket: a self-hoster's own, made with Object Lock"
. "$engine/scripts/selfhost/engine.sh"
(umask 077; mkdir -p "$home/keys" "$work/pki")
heads_secret=$(openssl rand -hex 24)
engine_authority "$work/pki" 2
engine_account "$work/heads.env" selfhost "$heads_secret"
engine_minio "$heads" jowgik-minio:built "$work/pki" "$work/heads.env" "$((port + 2))" "$((port + 3))"
engine_bucket "$work/pki" "$work/heads.env" "$((port + 2))" selfhost-heads
cp "$work/pki/ca.crt" "$home/keys/ca.crt"
engine_credential "$home/keys/credential" "https://127.0.0.1:$((port + 2))" us-east-1 selfhost "$heads_secret"
(umask 077; printf 'HEAD_STORE_BUCKET=selfhost-heads\n' > "$home/engine.env")

echo "== install"
(umask 077; : > "$work/up.log")
up --product "Self-host test" --retention-days 1 --port "$port"
sandbox_deploy_key=$(key_of "sandbox deploy")
sandbox_key=$(key_of "sandbox read-write")
production_deploy_key=$(key_of "production deploy")
production_key=$(key_of "production read-write")
export sandbox_deploy_key sandbox_key production_deploy_key production_key
if grep -rqF 'sreg_secret_' "$home"; then fail "a secret key was written into $home"; fi

# The commands $2 in the image $1, beside the first act's files and the SDK's sources; the keys come by the environment alone.
in_app() {
  docker run --rm --network host -e HOME=/tmp -e SREG_URL="http://127.0.0.1:$port" -e sandbox_deploy_key -e sandbox_key -e production_deploy_key -e production_key \
    -v "$engine/scripts/selfhost/first-act:/act:ro" -v "$engine/$(. "$engine/scripts/selfhost/engine.sh" && engine_source "copy sdk/typescript"):/sdk/typescript:ro" -v "$engine/$(. "$engine/scripts/selfhost/engine.sh" && engine_source "copy sdk/python"):/sdk/python:ro" "$1" sh -euc "mkdir /tmp/app && cp /act/* /tmp/app && $2"
}
echo "== acts: the TypeScript SDK"
in_app node:22 "cp -r /sdk/typescript /tmp/sdk && cd /tmp/sdk && npm ci --silent && npm run build --silent
  cd /tmp/app && npm init -y > /dev/null && npm install --silent /tmp/sdk
  SREG_DEPLOY_KEY=\$sandbox_deploy_key SREG_SECRET_KEY=\$sandbox_key node first-act.mjs sandbox
  SREG_DEPLOY_KEY=\$production_deploy_key SREG_SECRET_KEY=\$production_key node first-act.mjs production" | tee "$work/typescript.log"

echo "== up.sh again, as an upgrade runs it"
up
if grep -qF 'sreg_secret_' "$work/up.log"; then fail "up.sh showed a secret key a second time"; fi

echo "== acts: the Python SDK"
in_app python:3.12-slim "cp -r /sdk/python /tmp/sdk && pip install --quiet --root-user-action=ignore --disable-pip-version-check /tmp/sdk
  cd /tmp/app
  SREG_DEPLOY_KEY=\$sandbox_deploy_key SREG_SECRET_KEY=\$sandbox_key python first-act.py sandbox
  SREG_DEPLOY_KEY=\$production_deploy_key SREG_SECRET_KEY=\$production_key python first-act.py production" | tee "$work/python.log"

for sdk in typescript python; do
  for environment in sandbox production; do
    grep -qF "$sdk $environment: applied, note " "$work/$sdk.log" || fail "no applied act through $sdk in $environment"
    grep -qF "$sdk $environment: refused JG1250, kept as " "$work/$sdk.log" || fail "no refused act through $sdk in $environment"
  done
done
echo "selfhost test: passed at $(git rev-parse HEAD)"
