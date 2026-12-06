#!/usr/bin/env bash
# Build amber-dos inside the official Rust container.
# The binary ends up in ./target/release/amber-dos, owned by you.
#
#   ./build.sh            release build
#   ./build.sh --debug    debug build
#   RUST_IMAGE=rust:1.85 ./build.sh   pin a toolchain version
set -euo pipefail

#cd "$(dirname "$0")"
#pwd

IMAGE="${RUST_IMAGE:-docker.io/library/rust:latest}"
ENGINE="${CONTAINER_ENGINE:-$(command -v docker || true)}"
[[ -n "$ENGINE" ]] || { echo "error: docker not found" >&2; exit 1; }

PROFILE_FLAG="--release"
[[ "${1:-}" == "--debug" ]] && PROFILE_FLAG=""

# Keep the crate registry inside the project so repeat builds don't re-download.
mkdir -p .cargo-home

# Rootful docker is never used, because access to it is root access to the host
# (GEDT-AR-00061), so the build stops unless docker is rootless.
# Rootless docker maps container root to you, so build output is owned by you
# without a user flag.
# The engine reports rootless mode as the "name=rootless" entry of its security options;
# any other output, or a failing `info`, stops the build.
# Engine output is only compared as text, never evaluated.
ROOTLESS_DOCKER_RE='^\[(.*,)?"name=rootless(,[^"]*)?"(,.*)?\]$'
is_rootless_docker() {
    local security_options
    security_options="$("$ENGINE" info --format '{{json .SecurityOptions}}' 2>/dev/null)" \
        || return 1
    [[ "$security_options" =~ $ROOTLESS_DOCKER_RE ]]
}
if ! is_rootless_docker; then
    echo "error: docker is not rootless, or docker info failed;" \
        "rootful docker is never used, so run rootless docker" >&2
    exit 1
fi
USER_ARGS=()

# :Z relabels the mount for SELinux (Fedora/RHEL); harmless elsewhere.
"$ENGINE" run --rm \
    "${USER_ARGS[@]}" \
    -v "$PWD":/app:Z \
    -w /app \
    -e CARGO_HOME=/app/.cargo-home \
    "$IMAGE" \
    cargo build $PROFILE_FLAG

BIN="target/${PROFILE_FLAG:+release}${PROFILE_FLAG:-debug}/amber-dos"
echo
echo "Built $BIN — run it with: ./$BIN"
