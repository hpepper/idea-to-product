#!/usr/bin/env bash
# Version rule of devtools, WFST-AR-00110:
# a branch that changes the devtools program code, its manifest, or its lock file
# must set the devtools package version higher than the version on the base branch.
#
#   devtools/scripts/check_version.sh <base ref>    run from the repository root
#
# <base ref> is a git revision that holds the base branch, for example origin/master.
# Exit status 0 when the rule holds, 1 when it is broken, 2 on a usage or input error.
set -euo pipefail

if [[ $# -ne 1 || -z "$1" ]]; then
    echo "usage: devtools/scripts/check_version.sh <base ref>" >&2
    exit 2
fi
base_ref="$1"
# A ref that starts with "-" would read as an option to git, so it is refused outright.
if [[ "${base_ref}" == -* ]]; then
    echo "error: base ref '${base_ref}' starts with -" >&2
    exit 2
fi
manifest="devtools/Cargo.toml"

# Reads the version of the [package] table from a manifest on standard input.
# The value may be a basic or a literal TOML string, and a line may end in a comment.
package_version() {
    awk -v sq="'" '
        /^[[:space:]]*\[/ {
            in_package = ($0 ~ /^[[:space:]]*\[package\][[:space:]]*(#.*)?$/)
        }
        in_package && /^[[:space:]]*version[[:space:]]*=/ {
            value = $0
            sub(/^[[:space:]]*version[[:space:]]*=[[:space:]]*/, "", value)
            quote = substr(value, 1, 1)
            if (quote != "\"" && quote != sq) { exit }
            value = substr(value, 2)
            end = index(value, quote)
            if (end == 0) { exit }
            rest = substr(value, end + 1)
            if (rest !~ /^[[:space:]]*(#.*)?$/) { exit }
            print substr(value, 1, end - 1)
            exit
        }
    '
}

# Prints the three numbers of a MAJOR.MINOR.PATCH version, or fails.
version_parts() {
    if [[ ! "$1" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]]; then
        return 1
    fi
    echo "${BASH_REMATCH[1]} ${BASH_REMATCH[2]} ${BASH_REMATCH[3]}"
}

if ! git rev-parse --verify --quiet "${base_ref}^{commit}" >/dev/null; then
    echo "error: base ref '${base_ref}' is not a commit" >&2
    exit 2
fi

# A base branch without devtools has no version to exceed.
if ! git cat-file -e "${base_ref}:${manifest}" 2>/dev/null; then
    echo "Version rule: ${manifest} is new on this branch."
    exit 0
fi

if git diff --quiet "${base_ref}" -- devtools/src "${manifest}" devtools/Cargo.lock; then
    echo "Version rule: no change to the devtools code, manifest, or lock file."
    exit 0
fi

base_version="$(git show "${base_ref}:${manifest}" | package_version)"
branch_version="$(package_version <"${manifest}")"
if ! read -r base_major base_minor base_patch < <(version_parts "${base_version}"); then
    echo "error: the base version '${base_version}' is not MAJOR.MINOR.PATCH" >&2
    exit 2
fi
if ! read -r major minor patch < <(version_parts "${branch_version}"); then
    echo "error: the branch version '${branch_version}' is not MAJOR.MINOR.PATCH" >&2
    exit 1
fi

if ((major > base_major ||
    (major == base_major && minor > base_minor) ||
    (major == base_major && minor == base_minor && patch > base_patch))); then
    echo "Version rule: ${branch_version} is higher than ${base_version} on ${base_ref}."
    exit 0
fi
echo "error: devtools code, manifest, or lock file changed, but version ${branch_version} is not higher than ${base_version} on ${base_ref}" >&2
exit 1
