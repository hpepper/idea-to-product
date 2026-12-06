#!/bin/bash
set -euo pipefail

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

# docker run -it --rm -v $(pwd)/sad2md:/home/builder/project -v $(pwd)/bin:/home/builder/bin rust:1.98 /home/builder/project/release.sh

# https://hub.docker.com/_/rust
docker run -it --rm -v "$(pwd)":/home/builder/project -v "$(pwd)/bin":/home/builder/bin -w /home/builder rust:1.98 ./project/sad2md/release.sh
#docker run -it --rm -v $(pwd):/home/builder/project -v $(pwd)/bin:/home/builder/bin -w /home/builder rust:1.98 ./project/aws2xml/build.sh

cp bin/sad2md "$HOME/bin"
