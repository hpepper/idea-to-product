#!/usr/bin/env bash
# Build tui_editor inside a pinned Rust container and run the supply-chain checks.
# The binary ends up in tui_editor/target/release/tui_editor, owned by you.
# The build fails on any unignored `cargo audit` or `cargo deny` finding (GEDT-AR-00025).
# The checks use the shared policy files in devtools/scripts.
#
#   devtools/scripts/build_tui_editor.sh            release build
#   devtools/scripts/build_tui_editor.sh --debug    debug build
#   RUST_IMAGE=<image>:<tag>@sha256:<digest> devtools/scripts/build_tui_editor.sh
#       use another pinned toolchain
#
# Runs from any directory.
set -euo pipefail

SCRIPTS_DIR="$(cd "$(dirname "$0")" && pwd)"
# This file lives in devtools/scripts, two levels below the repository root.
# The build output and the crate registry cache stay in the crate directory.
cd "$SCRIPTS_DIR/../../tui_editor"

# Pinned by version and digest so that a retagged upstream image cannot change the build.
# Update the tag and the digest together.
PINNED_RUST_IMAGE="docker.io/library/rust:1.100.0-trixie@sha256:223cc32ddca8f3ee90c436dbc94b6b5f052ea7f9653c5201e9612f08ad7d21b8"
IMAGE="${RUST_IMAGE:-$PINNED_RUST_IMAGE}"
# The whole value must be an image reference with a version tag and a digest.
# Anchoring both ends rejects values that the engine would parse as an option,
# and the tag keeps the toolchain version visible next to the digest.
# Registry: lowercase host, optional port. Repository: lowercase path components.
IMAGE_NAME_RE='[a-z0-9]+([._-][a-z0-9]+)*(:[0-9]+)?(/[a-z0-9]+([._-]+[a-z0-9]+)*)*'
IMAGE_TAG_RE='[A-Za-z0-9_][A-Za-z0-9._-]{0,127}'
PINNED_IMAGE_RE="^${IMAGE_NAME_RE}:${IMAGE_TAG_RE}@sha256:[0-9a-f]{64}\$"
if [[ ! "$IMAGE" =~ $PINNED_IMAGE_RE ]]; then
    echo "error: RUST_IMAGE must be pinned by digest, with a version tag (<image>:<tag>@sha256:<digest>)" >&2
    exit 1
fi

# Tool versions are pinned and installed with --locked for reproducible checks.
CARGO_AUDIT_VERSION="0.23.0"
CARGO_DENY_VERSION="0.22.0"

ENGINE="${CONTAINER_ENGINE:-$(command -v docker || true)}"
[[ -n "$ENGINE" ]] || { echo "error: docker not found" >&2; exit 1; }

PROFILE_FLAG="--release"
PROFILE_DIR="release"
# Unknown arguments fail, so a typo such as --relase does not silently build release.
case "$#:${1:-}" in
    0:) ;;
    1:--debug)
        PROFILE_FLAG=""
        PROFILE_DIR="debug"
        ;;
    *)
        echo "usage: $0 [--debug]" >&2
        exit 1
        ;;
esac

# Keep the crate registry inside the project so repeat builds don't re-download.
# .gitignore excludes the cache from commits.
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

# The container script reads its inputs from the environment,
# never from interpolated text.
# CARGO_TARGET_DIR overrides .cargo/config.toml,
# whose /tmp target dir is lost with the container.
# `cargo install` is a no-op when the pinned version is already in .cargo-home.
# `--deny warnings` turns unmaintained, unsound, and yanked advisories into failures.
# check_advisory_ignores.sh first proves that both tools share one exception list.
# No audit.toml in CARGO_HOME, because a list there would bypass the mirrored lists.
# `cargo audit` reads .cargo/audit.toml from its working directory,
# so it runs in devtools/scripts.
# `--config` makes `cargo deny` use the shared policy,
# instead of a missing local deny.toml.
# Audit and deny run before the build,
# so a flagged dependency never runs its build script or proc macros on the mounts.
# Neither check needs a build: audit reads Cargo.lock, and deny reads `cargo metadata`.
# shellcheck disable=SC2016 # Expanded by bash inside the container, not here.
CONTAINER_SCRIPT='
set -euo pipefail
bash ../devtools/scripts/check_advisory_ignores.sh
test ! -e "$CARGO_HOME/audit.toml"
cargo install --locked cargo-audit --version "$CARGO_AUDIT_VERSION"
cargo install --locked cargo-deny --version "$CARGO_DENY_VERSION"
(cd ../devtools/scripts && cargo audit --deny warnings --file /src/tui_editor/Cargo.lock)
cargo deny --locked --config ../devtools/scripts/deny.toml check --deny warnings
cargo build --locked $PROFILE_FLAG
'

# The sibling directories keep their relative paths,
# so the `../sad_xml_sql` path dependency and the devtools/scripts policy files resolve.
# Only tui_editor is writable; the siblings are read-only inputs.
# :Z relabels the private tui_editor mount for SELinux (Fedora/RHEL); harmless elsewhere.
# :z relabels the shared read-only mounts, so other builds can still use them.
# "--" ends the engine options, so the image is never parsed as an option.
"$ENGINE" run --rm \
    "${USER_ARGS[@]}" \
    -v "$PWD":/src/tui_editor:Z \
    -v "$PWD/../sad_xml_sql":/src/sad_xml_sql:ro,z \
    -v "$SCRIPTS_DIR":/src/devtools/scripts:ro,z \
    -w /src/tui_editor \
    -e CARGO_HOME=/src/tui_editor/.cargo-home \
    -e CARGO_TARGET_DIR=/src/tui_editor/target \
    -e CARGO_AUDIT_VERSION="$CARGO_AUDIT_VERSION" \
    -e CARGO_DENY_VERSION="$CARGO_DENY_VERSION" \
    -e PROFILE_FLAG="$PROFILE_FLAG" \
    -- \
    "$IMAGE" \
    bash -c "$CONTAINER_SCRIPT"

BIN="target/$PROFILE_DIR/tui_editor"
echo
echo "Built $PWD/$BIN, run it with: $PWD/$BIN"
