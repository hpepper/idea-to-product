#!/usr/bin/env bash
# Dependency checks of GEDT-AR-00025 for sad2md and sad_xml_sql,
# the checked crates of GEDT-AR-00060 that have no build script running these checks.
# build_gui_editor.sh and build_tui_editor.sh run the same checks for their own crates.
# Fails on any `cargo audit` or `cargo deny` finding that no committed ignore entry lists.
# The checks run in the pinned tool image through tool_image.sh,
# which refuses rootful docker (GEDT-AR-00061) and mounts the repository read-only:
#
#   devtools/scripts/check_dependencies.sh
#
# CONTAINER_ENGINE and RUST_IMAGE work as for tool_image.sh.

# The crate list is fixed here and never read from the caller.
DEPENDENCY_CHECKED_CRATES=(sad2md sad_xml_sql)

# The container script reads the crate names as arguments, never from interpolated text.
# tool_image.sh mounts the repository at /repo.
# check_advisory_ignores.sh first proves that both tools share one exception list.
# `cargo audit` reads .cargo/audit.toml from its working directory,
# so it runs in devtools/scripts.
# deny.toml is the shared policy of the crates other than gui_editor.
# Both tools keep their advisory databases in the container /tmp,
# so each run reads only databases that it fetched itself (GEDT-AR-00059):
# cargo-audit through --db, and cargo-deny through the db-path of deny.toml.
# Both tools run by the absolute paths that check_tool_image checked,
# because `cargo audit` and `cargo deny` would follow an [alias] in a cargo config file.
# Neither check builds a crate, so no dependency build script or proc macro runs:
# audit reads Cargo.lock, and deny reads `cargo metadata`.
# shellcheck disable=SC2016 # Expanded by bash inside the container, not here.
DEPENDENCY_CHECK_SCRIPT='
set -euo pipefail
export ADVISORY_DB_DIR=/tmp/advisory-dbs
SCRIPTS_DIR=/repo/devtools/scripts
bash "$SCRIPTS_DIR/check_advisory_ignores.sh"
for crate in "$@"; do
    echo "Dependency checks: $crate" >&2
    (cd "$SCRIPTS_DIR" &&
        /usr/local/cargo/bin/cargo-audit audit --db "$ADVISORY_DB_DIR/cargo-audit" --deny warnings \
        --file "/repo/$crate/Cargo.lock")
    /usr/local/cargo/bin/cargo-deny --manifest-path "/repo/$crate/Cargo.toml" --locked \
        --config "$SCRIPTS_DIR/deny.toml" check --deny warnings
done
'

check_dependencies_main() {
    set -euo pipefail
    if [[ $# -ne 0 ]]; then
        echo "usage: $0" >&2
        return 1
    fi
    # shellcheck source=SCRIPTDIR/tool_image.sh
    source "$(dirname "${BASH_SOURCE[0]}")/tool_image.sh"
    BASE_IMAGE="${RUST_IMAGE:-$PINNED_RUST_IMAGE}"
    require_pinned_base_image "$BASE_IMAGE"
    select_engine
    select_user_args
    ensure_tool_image
    run_in_tool_image gui_editor bash -c "$DEPENDENCY_CHECK_SCRIPT" check_dependencies \
        "${DEPENDENCY_CHECKED_CRATES[@]}"
}

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
    check_dependencies_main "$@"
fi
