#!/usr/bin/env bash
# down.sh: stops an engine up.sh started.
#   scripts/selfhost/down.sh <folder>                  stops its containers; up.sh <folder> starts it again with everything it held
#   scripts/selfhost/down.sh <folder> --delete-data    removes its containers and its Postgres volume: every wall and act it held
# It touches only the three containers and the one volume up.sh named after the folder, and never the folder itself, which holds the keys:
# remove that by hand once you need none of them. Your bucket, and a Postgres of your own, are not touched.
set -euo pipefail

fail() { printf 'down: %s\n' "$1" >&2; exit 1; }
usage="usage: scripts/selfhost/down.sh <folder> [--delete-data]"
[ $# -eq 1 ] || { [ $# -eq 2 ] && [ "$2" = --delete-data ]; } || fail "$usage"
[ -f "$1/port" ] || fail "$1 is not a folder up.sh made"
home=$(cd "$1" && pwd)
name=$(basename "$home")

for role in sealer front postgres; do
  if docker container inspect "$name-$role" > /dev/null 2>&1; then
    docker stop "$name-$role" > /dev/null
    printf 'stopped %s\n' "$name-$role"
    if [ $# -eq 2 ]; then
      docker rm "$name-$role" > /dev/null
      printf 'removed the container %s\n' "$name-$role"
    fi
  fi
done
if [ $# -eq 2 ]; then
  if docker volume inspect "$name-postgres" > /dev/null 2>&1; then
    docker volume rm "$name-postgres" > /dev/null
    printf 'removed the volume %s\n' "$name-postgres"
  fi
fi
