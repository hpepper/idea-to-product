#!/usr/bin/env bash
# Builds aws2xml with the host cargo.
#
#   devtools/scripts/build_aws2xml.sh            release build
#   devtools/scripts/build_aws2xml.sh --debug    debug build
#
# Runs from any directory.
set -euo pipefail

PROFILE_ARGS=(--release)
[[ "${1:-}" == "--debug" ]] && PROFILE_ARGS=()

export PATH="$HOME/.cargo/bin:$PATH"

# This file lives in devtools/scripts, two levels below the repository root.
cd "$(dirname -- "${BASH_SOURCE[0]}")/../../aws2xml"
cargo build "${PROFILE_ARGS[@]}"
