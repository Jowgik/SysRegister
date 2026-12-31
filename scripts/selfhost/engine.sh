#!/usr/bin/env bash
# engine.sh: the steps that stand up an engine, each once: its Postgres, its head store, its keys, its settings file, its front and its
# sealer. It is sourced, never run, by scripts/release/images.sh, which makes a release's image, and by the two callers that stand one up:
#   scripts/selfhost/up.sh   an engine a developer keeps on their own machine or server: a named volume, fresh passwords, their folder, and
#                            a head store of their own, so it calls none of the steps that make one;
#   scripts/box/stack.sh     the engine the tests meet, its head store included: thrown away with the run, at the cell's limits.
# A step is given everything that differs between the two (names, ports, limits, passwords, folders) and holds what does not. It
# answers 0, or says what failed on stderr and answers 1; it removes nothing.
#
# The settings file is scripts/release/config/engine.env.template with its values filled in, the same file a control server's engine
# reads, so a program finds its files where that template says: under ENGINE_KEYS, each file mounted alone, so the front's container
# never holds the sealer's seed.

ENGINE_TREE=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
ENGINE_TEMPLATE=$ENGINE_TREE/scripts/release/config/engine.env.template
ENGINE_LOGINS=$ENGINE_TREE/scripts/release/postgres/logins.sql
# Where the template's file settings point, and where the units of a release find their binaries.
ENGINE_KEYS=/var/lib/sreg-engine
ENGINE_BIN=/opt/sreg/current/bin
# A release's image, tagged with the engine commit it was built from: scripts/release/images.sh publishes it, and up.sh
# pulls it by the digest the release signed, never by the tag.
ENGINE_IMAGE=ghcr.io/jowgik/sysregister-engine

engine_fail() { printf 'engine: %s\n' "$1" >&2; return 1; }

# What the public tree's PUBLIC_SOURCE (scripts/release/split.py) says of $1: "engine", "cosign", or "copy <path>", whose answer is the
# path that folder of the engine's repository has in the public tree.
engine_source() {
  local line
  [ -f "$ENGINE_TREE/PUBLIC_SOURCE" ] || { engine_fail "$ENGINE_TREE has no PUBLIC_SOURCE: it is no release of github.com/Jowgik/SysRegister"; return 1; }
  while IFS= read -r line; do
    case "$line" in "$1 "*) printf '%s\n' "${line#"$1 "}"; return 0 ;; esac
  done < "$ENGINE_TREE/PUBLIC_SOURCE"
  engine_fail "PUBLIC_SOURCE does not name $1"
}

# The digest of the image $1:$2, which is on this machine: <repository>@sha256:..., the name that can only ever be this image.
engine_digest() {
  local digests digest
  digests=$(docker image inspect -f '{{range .RepoDigests}}{{println .}}{{end}}' "$1:$2") || { engine_fail "$1:$2 is not on this machine"; return 1; }
  while IFS= read -r digest; do
    case "$digest" in "$1@sha256:"*) printf '%s\n' "$digest"; return 0 ;; esac
  done <<< "$digests"
  engine_fail "$1:$2 has no digest of its registry"
}

# The text of the file a release signs for its image, two lines and no other: "engine <commit>", the engine commit $1 the image was built
# from, and "image <repository>@sha256:<64 hex>", its digest $2. images.sh writes it; engine_signed_image and split.py read it.
engine_signed_text() { printf 'engine %s\nimage %s\n' "$1" "$2"; }

# The digest the file $1 names, once the file is of that form, for ENGINE_IMAGE, and of the engine commit $2. Its signature is the caller's
# to verify first.
engine_signed_image() {
  local text commit digest hash
  text=$(cat "$1") || { engine_fail "$1 was not read"; return 1; }
  commit=${text%%$'\n'*}
  commit=${commit#"engine "}
  digest=${text##*$'\n'"image "}
  [ "$text" = "$(engine_signed_text "$commit" "$digest")" ] || { engine_fail "$1 is not the two lines \"engine <commit>\" and \"image <digest>\""; return 1; }
  hash=${digest#"$ENGINE_IMAGE@sha256:"}
  case "$hash" in *[!0-9a-f]*) hash="" ;; esac
  [ "${#hash}" -eq 64 ] && [ "$digest" = "$ENGINE_IMAGE@sha256:$hash" ] || { engine_fail "$1 names [$digest], which is no digest of $ENGINE_IMAGE"; return 1; }
  [ "$commit" = "$2" ] || { engine_fail "$1 is signed for engine commit $commit, and this release is engine commit $2"; return 1; }
  printf '%s\n' "$digest"
}

# Waits up to $1 seconds for the command in the rest of the words to succeed.
engine_wait() {
  local seconds=$1
  shift
  local tick
  for tick in $(seq 1 "$seconds"); do
    if "$@" > /dev/null 2>&1; then return 0; fi
    sleep 1
  done
  return 1
}

# The sealer's key pair (Ed25519, RFC 8032): its public half's 32 bytes in the file $2, then its seed's 32 bytes in the file $1. The
# seed is written last, so a seed that is there has its public half beside it.
engine_keypair() {
  local seed=$1 public=$2 pem
  pem=$(openssl genpkey -algorithm ed25519) || { engine_fail "openssl made no Ed25519 key"; return 1; }
  (umask 077; printf '%s\n' "$pem" | openssl pkey -pubout -outform DER | tail -c 32 > "$public")
  (umask 077; printf '%s\n' "$pem" | openssl pkey -outform DER | tail -c 32 > "$seed")
  [ "$(wc -c < "$seed")" -eq 32 ] && [ "$(wc -c < "$public")" -eq 32 ] || { engine_fail "the sealer's seed or public key is not 32 bytes"; return 1; }
}

# A certificate authority of this engine's own and the head store's certificate for 127.0.0.1 under it, in the folder $1, for $2 days.
engine_authority() {
  local pki=$1 days=$2
  printf 'subjectAltName=IP:127.0.0.1\nbasicConstraints=CA:FALSE\nkeyUsage=digitalSignature\nextendedKeyUsage=serverAuth\n' > "$pki/ext.cnf"
  { openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$pki/ca.key" -out "$pki/ca.crt" -days "$days" \
      -subj "/CN=head store CA" -addext "basicConstraints=critical,CA:TRUE" -addext "keyUsage=critical,keyCertSign" \
    && openssl req -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$pki/private.key" -out "$pki/leaf.csr" -subj "/CN=minio" \
    && openssl x509 -req -in "$pki/leaf.csr" -CA "$pki/ca.crt" -CAkey "$pki/ca.key" -CAcreateserial -out "$pki/public.crt" -days "$days" \
      -extfile "$pki/ext.cnf"; } 2> "$pki/openssl.log" || { cat "$pki/openssl.log" >&2; engine_fail "the head store's certificate was not made"; return 1; }
}

# Postgres in the container $1 on 127.0.0.1:$2 from the image $3. The words up to -- are docker's (limits, the volume, the superuser's
# password), the words after it Postgres's. A password is checked on 127.0.0.1 too: the image's own rule there is trust.
engine_postgres() {
  local name=$1 port=$2 image=$3
  shift 3
  local docker_words=()
  while [ $# -gt 0 ] && [ "$1" != -- ]; do docker_words+=("$1"); shift; done
  [ $# -gt 0 ] || { engine_fail "engine_postgres: no -- between docker's words and Postgres's"; return 1; }
  shift
  docker run -d --name "$name" --network host -e POSTGRES_INITDB_ARGS=--auth-host=scram-sha-256 "${docker_words[@]}" "$image" \
    -c port="$port" -c listen_addresses=127.0.0.1 "$@" > /dev/null || { engine_fail "postgres did not start"; return 1; }
  engine_postgres_ready "$name" "$port"
}

engine_postgres_ready() {
  engine_wait 60 docker exec "$1" pg_isready -h 127.0.0.1 -p "$2" -q || { docker logs "$1" 2>&1; engine_fail "postgres not ready within 60 s"; return 1; }
}

# The logins of scripts/release/postgres/logins.sql, neither a superuser, in the container $1 at port $2. Their passwords are the
# caller's SREG_PRODUCTS_PASSWORD and SREG_SECRETS_PASSWORD, exported: they are in no argument. Run again, it changes nothing else.
engine_logins() {
  docker exec -i -e SREG_PRODUCTS_PASSWORD -e SREG_SECRETS_PASSWORD "$1" psql -X -U postgres -p "$2" -v ON_ERROR_STOP=1 -q -f - \
    < "$ENGINE_LOGINS" > /dev/null || { engine_fail "the products and secrets logins were not made"; return 1; }
}

# The database $3, owned by the login $4, in the container $1 at port $2; one that is there is left as it is.
engine_database() {
  local name=$1 port=$2 database=$3 owner=$4 held
  held=$(docker exec "$name" psql -X -U postgres -p "$port" -v ON_ERROR_STOP=1 -At -c "SELECT 1 FROM pg_database WHERE datname = '$database'") \
    || { engine_fail "the databases were not read"; return 1; }
  [ "$held" != 1 ] || return 0
  docker exec "$name" psql -X -U postgres -p "$port" -v ON_ERROR_STOP=1 -q -c "CREATE DATABASE $database OWNER $owner" > /dev/null \
    || { engine_fail "the database $database was not made"; return 1; }
}

# The head store's account in the file $1: MinIO's root user $2 and password $3, as MinIO's container reads them.
engine_account() { (umask 077; printf 'MINIO_ROOT_USER=%s\nMINIO_ROOT_PASSWORD=%s\n' "$2" "$3" > "$1"); }

# MinIO over HTTPS in the container $1 from the image $2, its certificates the folder $3, its account the file $4, on 127.0.0.1:$5 with
# its console on 127.0.0.1:$6. The rest of the words are docker's.
engine_minio() {
  local name=$1 image=$2 pki=$3 account=$4 port=$5 console=$6
  shift 6
  docker run -d --name "$name" --network host -v "$pki:/root/.minio/certs:ro" -e HOME=/root --env-file "$account" "$@" "$image" server /data \
    --address "127.0.0.1:$port" --console-address "127.0.0.1:$console" > /dev/null || { engine_fail "minio did not start"; return 1; }
  engine_minio_ready "$name" "$pki" "$port"
}

engine_minio_ready() {
  engine_wait 60 curl -sf --cacert "$2/ca.crt" "https://127.0.0.1:$3/minio/health/ready" || { docker logs "$1" 2>&1; engine_fail "minio not ready within 60 s"; return 1; }
}

# One signed request to the bucket $4 of the MinIO at port $3, as the account in the file $2, trusting the authority of the folder $1;
# the rest of the words are curl's. The account goes to curl on its standard input: it is in no argument.
engine_bucket_asked() {
  local pki=$1 account=$2 port=$3 bucket=$4 name value user="" password=""
  shift 4
  while IFS='=' read -r name value; do
    case "$name" in MINIO_ROOT_USER) user=$value ;; MINIO_ROOT_PASSWORD) password=$value ;; esac
  done < "$account"
  printf 'user = "%s:%s"\n' "$user" "$password" | curl -K - -sf --cacert "$pki/ca.crt" --aws-sigv4 "aws:amz:us-east-1:s3" "$@" "https://127.0.0.1:$port/$bucket" > /dev/null
}

# The bucket $4 with Object Lock, which S3 gives a bucket only as it is made; one that is there is left as it is. Arguments as above.
engine_bucket() {
  if engine_bucket_asked "$1" "$2" "$3" "$4" --head; then return 0; fi
  engine_bucket_asked "$1" "$2" "$3" "$4" -X PUT -H "x-amz-bucket-object-lock-enabled: true" || { engine_fail "minio: the bucket with Object Lock was not made"; return 1; }
}

# The head store's credential, the file $1 that both programs read (crates/sealer/src/s3/credential_name.rs): the endpoint $2, the region
# $3, the access key's id $4 and its secret $5. No AWS name reaches a program's environment.
engine_credential() {
  (umask 077; printf 'AWS_ENDPOINT_URL=%s\nAWS_REGION=%s\nAWS_ACCESS_KEY_ID=%s\nAWS_SECRET_ACCESS_KEY=%s\n' "$2" "$3" "$4" "$5" > "$1")
}

# The settings file $1: the template with the values of the remaining words, each NAME=value, the last one of a name winning. A name the
# template does not hold is refused, and so is a setting left with no value; an optional setting (commented out) is written when given.
engine_settings() {
  local out=$1
  shift
  local -A given=() named=()
  local pair line name value optional lines=()
  for pair in "$@"; do given[${pair%%=*}]=${pair#*=}; done
  while IFS= read -r line; do
    case "$line" in '' | '#' | '# '*) continue ;; esac
    optional=no
    case "$line" in '#'*) optional=yes; line=${line#\#} ;; esac
    name=${line%%=*}
    value=${line#*=}
    named[$name]=yes
    if [ -n "${given[$name]:-}" ]; then value=${given[$name]}; fi
    if [ -n "$value" ]; then
      lines+=("$name=$value")
    elif [ "$optional" = no ]; then
      engine_fail "the setting $name has no value"
      return 1
    fi
  done < "$ENGINE_TEMPLATE"
  for name in "${!given[@]}"; do
    [ -n "${named[$name]:-}" ] || { engine_fail "$name is no setting of $ENGINE_TEMPLATE"; return 1; }
  done
  (umask 077; printf '%s\n' "${lines[@]}" > "$out.new") && mv "$out.new" "$out"
}

# The engine's image $1: the image $2 with the programs of the folder $3 in ENGINE_BIN (scripts/selfhost/Dockerfile). Docker is sent the
# Dockerfile and the three programs alone, readable by whichever user a container runs as.
engine_image() {
  tar -c --mode=0755 --owner=0 --group=0 -C "$ENGINE_TREE/scripts/selfhost" Dockerfile -C "$3" sreg-front sreg-sealer jowgik \
    | docker build -q -t "$1" --build-arg "TOOLCHAIN=$2" - > /dev/null || { engine_fail "the image $1 was not made"; return 1; }
}

# The front in the container $1 from the image $2, which holds the programs in ENGINE_BIN: the settings file $3, and of the folder $4 the
# sealer's public half (sealer.pub), the credential, and the head store's authority (ca.crt) when it has one of its own. The rest are
# docker's words.
engine_front() {
  local name=$1 image=$2 settings=$3 keys=$4
  shift 4
  engine_program sreg-front "$name" "$image" "$settings" "$keys" -v "$keys/sealer.pub:$ENGINE_KEYS/sealer.pub:ro" "$@"
}

# The sealer, as the front, with its seed, the file $5, in place of the public half: no other container holds it.
engine_sealer() {
  local name=$1 image=$2 settings=$3 keys=$4 seed=$5
  shift 5
  engine_program sreg-sealer "$name" "$image" "$settings" "$keys" -v "$seed:$ENGINE_KEYS/sealer.seed:ro" "$@" || return 1
  sleep 2
  engine_running "$name" || { docker logs "$name" 2>&1; engine_fail "the sealer stopped at start"; return 1; }
}

engine_program() {
  local program=$1 name=$2 image=$3 settings=$4 keys=$5
  shift 5
  local authority=()
  if [ -f "$keys/ca.crt" ]; then authority=(-v "$keys/ca.crt:$ENGINE_KEYS/ca.crt:ro"); fi
  docker run -d --name "$name" --network host -e HOME=/tmp --env-file "$settings" \
    -v "$keys/credential:$ENGINE_KEYS/credential:ro" "${authority[@]}" "$@" "$image" "$ENGINE_BIN/$program" > /dev/null \
    || { engine_fail "$program did not start"; return 1; }
}

engine_running() { [ "$(docker inspect -f '{{.State.Running}}' "$1" 2> /dev/null)" = true ]; }

# Waits up to 90 seconds for the front in the container $1 to answer at the URL $2.
engine_answers() {
  local name=$1 url=$2 tick
  for tick in $(seq 1 90); do
    if curl -sf "$url/v1/contract" > /dev/null 2>&1; then return 0; fi
    engine_running "$name" || { docker logs "$name" 2>&1; engine_fail "the front stopped before it answered"; return 1; }
    sleep 1
  done
  docker logs "$name" 2>&1
  engine_fail "the front did not answer within 90 s"
}
