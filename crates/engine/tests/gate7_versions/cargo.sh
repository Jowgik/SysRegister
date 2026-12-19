#!/bin/bash
# Runs cargo in the pinned image against this worktree and the container gate7-versions-pg.
cd "$(dirname "$0")/../../../.." || exit 1
exec docker run --rm --network host --user "$(id -u):$(id -g)" -e HOME=/tmp -e CARGO_HOME=/cargo -e DATABASE_URL=postgres://postgres:unit@127.0.0.1:55473/postgres -v "$PWD:/work" -v "$PWD/.cache/cargo:/cargo" -w /work jowgik-engine-rust:1.99.1 cargo "$@"
