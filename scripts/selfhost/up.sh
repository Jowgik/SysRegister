#!/usr/bin/env bash
# up.sh: the engine core on your own Linux machine or server (founder, 2026-12-28: "FSL gives you the right to self host"): Postgres,
# the front and the sealer, with keys made here, and one product with a sandbox and a live wall. The head store is an S3 bucket of yours.
#   scripts/selfhost/up.sh <folder> --product <name> --retention-days <n> [--port <n>]     the first time
#   scripts/selfhost/up.sh <folder>                                                        again: after a stop, or to upgrade
# Needs docker, cosign, curl, openssl and python3, and the network. Run it from a checkout of github.com/Jowgik/SysRegister.
#
# <folder> is yours and is made when it is not there; it is outside the checkout, holds every secret of the engine, and is readable by
# you alone. Its last part names the containers and the volume: /srv/shop gives shop-postgres, shop-front and shop-sealer.
#   engine.env    the settings, scripts/release/config/engine.env.template with its values
#   port          the first of its ports
#   keys/         the sealer's key pair, the operator's key (it makes products), and your bucket's credential and authority
#   postgres/     the passwords of the Postgres this script runs, when it runs one
#   product/      the ids of the product and its walls, no secret
# No program is in it: the front, the sealer and the jowgik command are in one image, published with the release (ENGINE_IMAGE in
# engine.sh). engine.image beside this script holds the engine commit and the image's digest, and engine.image.bundle the release key's
# signature of that file. The signature is verified with the release's public key, release.pub, the commit is held to PUBLIC_SOURCE's, and
# then exactly that digest is pulled, before anything is started; a file not verified or of another commit, or an image that is missing or
# another, stops the script.
#
# Your bucket, before the first run. It is made with Object Lock and takes If-None-Match on a write (crates/sealer/src/s3/mod.rs), and is
# best in another account. This script makes no bucket and no credential, and stops with the name of each needed setting it lacks:
#   <folder>/engine.env, a copy of the template    HEAD_STORE_BUCKET
#   <folder>/keys/credential, NAME=value lines     AWS_ACCESS_KEY_ID, AWS_SECRET_ACCESS_KEY and AWS_REGION, and AWS_ENDPOINT_URL only for a
#                                                  store that is not AWS S3
#   <folder>/keys/ca.crt                           the private authority of the endpoint's certificate, only if it has one
#
# --retention-days is how long your bucket keeps each signed head. Object Lock holds it against everyone until then, you included, so it
# is yours to choose. --port is the first of two ports in a row on 127.0.0.1 (7410 when not given): the front and Postgres.
#
# Your own Postgres: before the first run, give engine.env SREG_SANDBOX_URL, SREG_LIVE_URL and SREG_KEYS_URL, all three: three databases
# owned by one login that is no superuser. None is started here then. Any other line of engine.env left empty is filled in by this script,
# and the file then shows every value in use.
#
# No request is limited. To limit the requests a second each key may make, give engine.env SREG_SANDBOX_REQUESTS_A_SECOND or
# SREG_LIVE_REQUESTS_A_SECOND a whole number and run this script again.
#
# The product's four secret keys, a deploy key and a read-write key for its sandbox and for production, are printed once, when it is made
# (found.py); no file holds them. Again, this script verifies and pulls the engine image of the release the checkout is at, and replaces the
# front and the sealer with that image's; the databases, the heads, the keys and the product stay. At an earlier release it starts that
# release's programs again, but the databases stay as the later ones left them: going back whole takes a backup. down.sh stops it.
set -euo pipefail

tree=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
# shellcheck source=scripts/selfhost/engine.sh
. "$tree/scripts/selfhost/engine.sh"
fail() { printf 'up: %s\n' "$1" >&2; exit 1; }
say() { printf '%s\n' "$*"; }
usage="usage: scripts/selfhost/up.sh <folder> [--product <name>] [--retention-days <n>] [--port <n>]"

[ $# -ge 1 ] || fail "$usage"
case "$1" in -*) fail "$usage" ;; esac
folder=$1
shift
product=""; retention=""; asked_port=""
while [ $# -gt 0 ]; do
  [ $# -ge 2 ] || fail "$usage"
  case "$1" in
    --product) product=$2 ;;
    --retention-days) retention=$2 ;;
    --port) asked_port=$2 ;;
    *) fail "$usage" ;;
  esac
  shift 2
done
case "$retention$asked_port" in *[!0-9]*) fail "--retention-days and --port are whole numbers" ;; esac

[ "$(uname -s)" = Linux ] || fail "this runs on Linux: the containers share the host's network"
# The release this tree is, from PUBLIC_SOURCE alone: the engine commit its image was built from, the Cosign version it was signed with, and
# where this tree holds the Python SDK. The three files the image is verified with are beside this script (scripts/release/split.py).
commit=$(engine_source engine)
cosign_version=$(engine_source cosign)
python_sdk=$(engine_source "copy sdk/python")
release_key="$tree/scripts/selfhost/release.pub"
image_digest="$tree/scripts/selfhost/engine.image"
image_bundle="$tree/scripts/selfhost/engine.image.bundle"
[ -s "$release_key" ] || fail "$release_key is missing: the engine image cannot be verified without the release's public key"
[ -s "$image_digest" ] || fail "$image_digest is missing: it names the one engine image this release may run"
[ -s "$image_bundle" ] || fail "$image_bundle is missing: the engine image cannot be verified without the signature of its digest"
for tool in docker curl openssl python3; do command -v "$tool" > /dev/null 2>&1 || fail "$tool is required"; done
command -v cosign > /dev/null 2>&1 || fail "cosign is required to verify the engine image: it was signed with cosign $cosign_version"
docker info > /dev/null 2>&1 || fail "the docker daemon is not reachable"

umask 077
mkdir -p "$folder"
home=$(cd "$folder" && pwd)
case "$home/" in "$tree"/*) fail "$home is inside the checkout: the folder holds secrets, give one outside it" ;; esac
name=$(basename "$home")
case "$name" in [!a-z0-9]* | *[!a-z0-9-]*) fail "the folder's last part names the containers: lower-case letters, digits and hyphens, not $name" ;; esac
mkdir -p "$home/keys" "$home/product"

there() { docker container inspect "$1" > /dev/null 2>&1; }

# Reads the file $2, one NAME=value a line, into the associative array named $1. A name with no value is left out, and a file that is not
# there gives none. The last line counts whether or not it ends in a newline.
values_of() {
  local -n into=$1
  local line
  [ -f "$2" ] || return 0
  while IFS= read -r line || [ -n "$line" ]; do
    case "$line" in '' | '#'*) continue ;; *=*) ;; *) fail "$2 holds a line that is no NAME=value" ;; esac
    if [ -n "${line#*=}" ]; then into[${line%%=*}]=${line#*=}; fi
  done < "$2"
}

# The values engine.env holds already, yours or an earlier run's, and those of the head store's credential, always yours.
declare -A held=() credential=()
values_of held "$home/engine.env"
values_of credential "$home/keys/credential"
# Sets $1 to $2 when engine.env gives it no value.
filled() { [ -n "${held[$1]:-}" ] || held[$1]=$2; }

# The head store is the self-hoster's, so each of its settings is given or refused by its name, before anything is pulled or started. The
# names are the sealer's: crates/sealer/src/s3/settings.rs and crates/sealer/src/s3/credential_name.rs. The three of the credential are the
# ones HeadCredential::parse requires (crates/sealer/src/s3/credential.rs:50-52); what it reads as optional is not asked for here.
missing=0
needed() {
  [ -n "$1" ] && return 0
  printf 'up: %s is missing: give it a value in %s\n' "$2" "$3" >&2
  missing=$((missing + 1))
}
needed "${held[HEAD_STORE_BUCKET]:-}" HEAD_STORE_BUCKET "$home/engine.env"
for setting in AWS_ACCESS_KEY_ID AWS_SECRET_ACCESS_KEY AWS_REGION; do
  needed "${credential[$setting]:-}" "$setting" "$home/keys/credential"
done
[ "$missing" -eq 0 ] || exit 1

[ -n "${held[HEAD_STORE_RETENTION_DAYS]:-}" ] || [ -n "$retention" ] || fail "--retention-days is needed: how many days the head store keeps each signed head"
[ -z "$retention" ] || [ "${held[HEAD_STORE_RETENTION_DAYS]:-$retention}" = "$retention" ] || fail "engine.env keeps heads ${held[HEAD_STORE_RETENTION_DAYS]} days: change it there"
[ -f "$home/product/product.json" ] || [ -n "$product" ] || fail "--product is needed: the name of the product to make"

# The first run takes the names and the ports; a container or a volume of the name that another folder made is never touched.
if [ ! -f "$home/port" ]; then
  for role in postgres front sealer; do
    if there "$name-$role"; then fail "a container named $name-$role is here already and $home did not make it: give another folder name"; fi
    if docker volume inspect "$name-$role" > /dev/null 2>&1; then fail "a volume named $name-$role is here already and $home did not make it: give another folder name"; fi
  done
  [ -n "$asked_port" ] || asked_port=7410
  printf '%s\n' "$asked_port" > "$home/port"
fi
port=$(cat "$home/port")
[ -z "$asked_port" ] || [ "$asked_port" = "$port" ] || fail "$home is on port $port; the ports are chosen at the first run"
postgres_port=$((port + 1))

# Prints the engine image of this release by its digest, once the file that names the digest is verified as signed by the release key and
# names PUBLIC_SOURCE's engine commit, the image of that digest and no other is pulled, and it is made for this machine. Every later step
# names it by that digest, so what runs is what was signed.
released() {
  local digest pulled made here said
  said=$(cosign verify-blob --key "$release_key" --bundle "$image_bundle" "$image_digest" 2>&1) \
    || fail "$image_digest is not verified as signed by the release key (signed with cosign $cosign_version): nothing was pulled or started: $said"
  digest=$(engine_signed_image "$image_digest" "$commit") || fail "$image_digest does not name the image of this release: nothing was pulled or started"
  docker pull -q "$digest" > /dev/null || fail "$digest was not pulled: nothing was started"
  pulled=$(docker image inspect -f '{{range .RepoDigests}}{{println .}}{{end}}' "$digest") || fail "docker does not say which digest it pulled for $digest: nothing was started"
  grep -qxF -e "$digest" <<< "$pulled" || fail "the image pulled is not $digest: nothing was started"
  made=$(docker image inspect -f '{{.Architecture}}' "$digest") || fail "docker does not say which machine $digest is made for: nothing was started"
  here=$(docker version -f '{{.Server.Arch}}') || fail "docker does not say which machine this is: nothing was started"
  [ "$made" = "$here" ] || fail "$digest is made for $made and this machine is $here: nothing was started"
  printf '%s\n' "$digest"
}
as_me=(--user "$(id -u):$(id -g)" -e HOME=/tmp)
say "== the engine image of $commit: its signed digest verified, then that digest pulled"
image=$(released)

# A password of 48 hexadecimal characters in the file $1, made once.
password() {
  [ -s "$1" ] || openssl rand -hex 24 > "$1"
  cat "$1"
}

urls=0
for setting in SREG_SANDBOX_URL SREG_LIVE_URL SREG_KEYS_URL; do
  if [ -n "${held[$setting]:-}" ]; then urls=$((urls + 1)); fi
done
if [ -d "$home/postgres" ] || [ "$urls" -eq 0 ]; then
  say "== postgres: $name-postgres on 127.0.0.1:$postgres_port"
  mkdir -p "$home/postgres"
  superuser=$(password "$home/postgres/superuser")
  SREG_PRODUCTS_PASSWORD=$(password "$home/postgres/products")
  SREG_SECRETS_PASSWORD=$(password "$home/postgres/secrets")
  export SREG_PRODUCTS_PASSWORD SREG_SECRETS_PASSWORD
  if there "$name-postgres"; then
    docker start "$name-postgres" > /dev/null
    engine_postgres_ready "$name-postgres" "$postgres_port"
  else
    printf 'POSTGRES_PASSWORD=%s\n' "$superuser" > "$home/postgres/container.env"
    engine_postgres "$name-postgres" "$postgres_port" postgres:17.11 --restart unless-stopped --shm-size=512m \
      --env-file "$home/postgres/container.env" -v "$name-postgres:/var/lib/postgresql/data" --
  fi
  engine_logins "$name-postgres" "$postgres_port"
  # The engine's login owns its databases and is no superuser, so Postgres's row-level security holds it (crates/store/src/policy.rs).
  for database in sandbox live keys; do engine_database "$name-postgres" "$postgres_port" "$database" products; done
  own="postgres://products:$SREG_PRODUCTS_PASSWORD@127.0.0.1:$postgres_port"
  filled SREG_SANDBOX_URL "$own/sandbox"
  filled SREG_LIVE_URL "$own/live"
  filled SREG_KEYS_URL "$own/keys"
elif [ "$urls" -ne 3 ]; then
  fail "engine.env gives $urls of SREG_SANDBOX_URL, SREG_LIVE_URL and SREG_KEYS_URL: give all three, or none"
fi

if [ -f "$home/keys/ca.crt" ]; then filled HEAD_STORE_CA_FILE "$ENGINE_KEYS/ca.crt"; fi

say "== stop the front and the sealer of an earlier run"
for role in sealer front; do
  if there "$name-$role"; then
    docker stop "$name-$role" > /dev/null
    docker rm "$name-$role" > /dev/null
  fi
done

say "== keys: the sealer's and the operator's"
[ -s "$home/keys/sealer.seed" ] || engine_keypair "$home/keys/sealer.seed" "$home/keys/sealer.pub"
[ -s "$home/keys/operator.json" ] || docker run --rm "${as_me[@]}" -v "$home/keys:/keys" "$image" \
  "$ENGINE_BIN/jowgik" keys new --out /keys/operator.json > /dev/null
held[SREG_PORTAL_KEY]=$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1], encoding="utf-8"))["public"])' "$home/keys/operator.json")

filled SREG_FRONT_ADDRESS "127.0.0.1:$port"
filled SREG_LIVE_POOL 8
filled SREG_SEALER_INTERVAL_MS 1000
filled HEAD_STORE_RETENTION_DAYS "$retention"
values=()
for setting in "${!held[@]}"; do values+=("$setting=${held[$setting]}"); done
engine_settings "$home/engine.env" "${values[@]}"

host=${held[SREG_FRONT_ADDRESS]%:*}
if [ "$host" = 0.0.0.0 ]; then host=127.0.0.1; fi
url="http://$host:${held[SREG_FRONT_ADDRESS]##*:}"
say "== the front and the sealer"
engine_front "$name-front" "$image" "$home/engine.env" "$home/keys" --restart unless-stopped "${as_me[@]}"
engine_answers "$name-front" "$url"
engine_sealer "$name-sealer" "$image" "$home/engine.env" "$home/keys" "$home/keys/sealer.seed" --restart unless-stopped "${as_me[@]}"

# The product is made through the front's own routes by the Python SDK of this tree, signed by the operator's key.
say "== the product"
docker run --rm --network host "${as_me[@]}" -e PIP_DISABLE_PIP_VERSION_CHECK=1 -v "$tree/$python_sdk:/sdk:ro" \
  -v "$tree/scripts/selfhost/found.py:/found.py:ro" -v "$home/keys/operator.json:/operator.json:ro" -v "$home/product:/product" python:3.12-slim \
  sh -c 'cp -r /sdk /tmp/sdk && pip install --quiet --user /tmp/sdk && exec python /found.py "$@"' found "$url" /operator.json /product/product.json "$product"

say ""
say "The engine answers at $url. Its settings are in $home/engine.env."
