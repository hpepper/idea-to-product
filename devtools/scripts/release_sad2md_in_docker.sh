#!/bin/bash
set -euo pipefail

# Builds sad2md in a Rust container with release_sad2md.sh,
# and copies the binary to $HOME/bin.
#
#   devtools/scripts/release_sad2md_in_docker.sh    runs from any directory

# This file lives in devtools/scripts, two levels below the repository root.
cd "$(dirname -- "${BASH_SOURCE[0]}")/../.."

# Rootful docker is never used, because access to it is root access to the host
# (GEDT-AR-00061), so the build stops unless docker is rootless.
# Rootless docker maps container root to you, so the files the container writes are
# owned by you without a --user flag.
# Engine output is only compared as text, never evaluated.
ROOTLESS_DOCKER_RE='^\[(.*,)?"name=rootless(,[^"]*)?"(,.*)?\]$'
security_options="$(docker info --format '{{json .SecurityOptions}}' 2>/dev/null)" \
    || security_options=""
if [[ ! "$security_options" =~ $ROOTLESS_DOCKER_RE ]]; then
    echo "error: docker is not rootless, or docker info failed;" \
        "rootful docker is never used, so run rootless docker" >&2
    exit 1
fi


# https://hub.docker.com/_/rust
docker run -it --rm -v "$(pwd)":/home/builder/project -v "$(pwd)/bin":/home/builder/bin -w /home/builder rust:1.98 ./project/devtools/scripts/release_sad2md.sh

cp bin/sad2md "$HOME/bin"
