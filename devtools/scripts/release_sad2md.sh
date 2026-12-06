#!/bin/bash
# Builds the sad2md binary and copies it to the bin directory of the build container.
# release_sad2md_in_docker.sh runs this script inside the container.

set -e

export PATH="$HOME/.cargo/bin:$PATH"

# This file lives in devtools/scripts, two levels below the repository root.
cd "$(dirname -- "${BASH_SOURCE[0]}")/../../sad2md"
cargo build --release

cp /tmp/sad2md/release/sad2md "/home/builder/bin"
