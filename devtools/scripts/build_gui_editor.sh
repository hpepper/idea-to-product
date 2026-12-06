#!/usr/bin/env bash
# Build gui_editor inside the pinned tool image and run the supply-chain checks.
# The binary ends up in gui_editor/target/release/gui_editor, owned by you.
# The build fails on any unignored `cargo audit` or `cargo deny` finding (GEDT-AR-00025).
# The shellcheck gate of check_shellcheck.sh runs first (GEDT-AR-00055, GEDT-AR-00056).
# The tool image comes from Containerfile (GEDT-AR-00034);
# tool_image.sh builds it when its tag is missing and checks it before each use.
#
#   devtools/scripts/build_gui_editor.sh            release build
#   devtools/scripts/build_gui_editor.sh --debug    debug build
#   RUST_IMAGE=<image>:<tag>@sha256:<digest> devtools/scripts/build_gui_editor.sh
#       use another pinned base
#
# Runs from any directory.
set -euo pipefail

SCRIPTS_DIR="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=SCRIPTDIR/tool_image.sh
source "$SCRIPTS_DIR/tool_image.sh"
# shellcheck source=SCRIPTDIR/check_shellcheck.sh
source "$SCRIPTS_DIR/check_shellcheck.sh"

# The build output and the crate registry cache stay in the crate directory.
cd "$TOOL_IMAGE_GUI_DIR"

BASE_IMAGE="${RUST_IMAGE:-$PINNED_RUST_IMAGE}"
require_pinned_base_image "$BASE_IMAGE" || exit 1
select_engine || exit 1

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
# .gitignore excludes the cache and target/ from commits.
# The container writes only to these two directories, so neither may be a symlink.
require_writable_mount_dir .cargo-home || exit 1
require_writable_mount_dir target || exit 1
require_no_cargo_overrides .cargo-home . || exit 1

select_user_args
ensure_tool_image || exit 1

# The shellcheck gate (GEDT-AR-00055, GEDT-AR-00056) runs before the build container,
# so a script finding stops the build before any dependency code runs.
run_shellcheck_gate || exit 1

# The container script reads its inputs from the environment,
# never from interpolated text.
# CARGO_TARGET_DIR overrides .cargo/config.toml,
# whose /tmp target dir is lost with the container.
# `--deny warnings` turns unmaintained, unsound, and yanked advisories into failures.
# check_advisory_ignores.sh first proves that both tools share one exception list.
# cargo deny reads deny-gui_editor.toml, the gui_editor policy;
# deny.toml is the shared policy of the other crates.
# The policy files and .cargo/audit.toml live in devtools/scripts, mounted at /scripts;
# `cargo audit` reads .cargo/audit.toml from its working directory, so it runs there.
# Audit and deny run before the build,
# so a flagged dependency never runs its build script or proc macros on the /app mount.
# Neither check needs a build: audit reads Cargo.lock, and deny reads `cargo metadata`.
# Both tools keep their advisory databases in the container /tmp (R-T54-01):
# cargo-audit through --db, and cargo-deny through the db-path of the policy file.
# A database that an earlier container edited in .cargo-home therefore never applies.
# Both tools run by the absolute paths that check_tool_image checked,
# because `cargo audit` and `cargo deny` would follow an [alias] in a cargo config file.
# shellcheck disable=SC2016 # Expanded by bash inside the container, not here.
CONTAINER_SCRIPT='
set -euo pipefail
export ADVISORY_DB_DIR=/tmp/advisory-dbs
bash /scripts/check_advisory_ignores.sh
cd /scripts
/usr/local/cargo/bin/cargo-audit audit --db "$ADVISORY_DB_DIR/cargo-audit" --deny warnings --file /app/Cargo.lock
cd /app
/usr/local/cargo/bin/cargo-deny --locked --config /scripts/deny-gui_editor.toml check --deny warnings
cargo build --locked $PROFILE_FLAG
'

# The gui_editor source is mounted read-only,
# so no build script or proc macro can change a file that later runs on the host,
# such as this script, or a policy file such as deny-gui_editor.toml (D-T54-04).
# devtools/scripts is mounted read-only at /scripts for the same reason.
# Only target/ and .cargo-home/ are mounted writable, on top of the read-only /app.
# The read-only parent keeps the container from replacing either mount point,
# or from creating any other path in /app.
# The binary lands in target/, owned by you.
# The container /tmp stays writable, holds the advisory databases,
# and is lost with the container.
# :Z relabels the mounts for SELinux (Fedora/RHEL); harmless elsewhere.
# "--" ends the engine options, so the image is never parsed as an option.
"$ENGINE" run --rm \
    "${USER_ARGS[@]}" \
    -v "$PWD":/app:ro,Z \
    -v "$SCRIPTS_DIR":/scripts:ro,Z \
    -v "$PWD/target":/app/target:Z \
    -v "$PWD/.cargo-home":/app/.cargo-home:Z \
    -w /app \
    -e CARGO_HOME=/app/.cargo-home \
    -e CARGO_TARGET_DIR=/app/target \
    -e PROFILE_FLAG="$PROFILE_FLAG" \
    -- \
    "$TOOL_IMAGE" \
    bash -c "$CONTAINER_SCRIPT"

BIN="target/$PROFILE_DIR/gui_editor"
echo
echo "Built $PWD/$BIN, run it with: $PWD/$BIN"
