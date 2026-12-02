#!/usr/bin/env bash
# PreToolUse guard for the Write, Edit, and NotebookEdit tools,
# for every agent that has them.
# Requirements: WFST-AR-00126 and WFST-AR-00130 to WFST-AR-00132,
# in devtools/docs/REQUIREMENTS.md.
# Design: DD-013 in devtools/docs/DESIGN.md.
#
#   plan_state_write_guard.sh [docs-only]
#
# docs-only, for the business-analyst, the architect, and the planner,
# also limits the edits to Markdown and text files under <app>/docs,
# so that these agents cannot write code that runs on someone else's build.
# An agent edits only files inside the project directory.
# No agent edits the state file or the status report: only `planstatemachine` writes them.
# No agent edits the guards, the agent definitions, the Claude settings and instructions,
# the git configuration and hooks, editor tasks, or the tool build,
# because any of them could run code outside the guards or switch the guards off.
# Exit code 2 blocks the edit; every failure path exits 2 to fail closed,
# and the hook commands in the agent frontmatter end in `|| exit 2`.

block() {
    echo "Blocked: $1" >&2
    exit 2
}

# The C locale makes `tr` and the pattern matches below work on bytes,
# the same way whatever locale the agent session has.
export LC_ALL=C

# The argument count, not the value, decides, so an empty argument is refused too.
if (($# > 1)) || { (($# == 1)) && [[ "$1" != docs-only ]]; }; then
    block "the plan state write guard takes no argument but docs-only."
fi
scope="${1:-}"

if ! command -v jq >/dev/null 2>&1; then
    block "jq is not installed, so the plan state write guard cannot check the path."
fi

# realpath -m resolves '.', '..', repeated slashes,
# and the symbolic links of existing parts, also for a path that does not exist yet.
# It is GNU coreutils; the tool targets Linux, GEDT-AR-00049.
resolve() {
    realpath -m -- "$1" 2>/dev/null
}

project="${CLAUDE_PROJECT_DIR:-}"
if [[ "${project}" != /* ]]; then
    block "CLAUDE_PROJECT_DIR is not an absolute path, so the file path cannot be checked."
fi
if ! project=$(resolve "${project}") || [[ "${project}" != /* ]]; then
    block "the project directory cannot be resolved."
fi

# Every path the request names is checked, one per line,
# so a second path key cannot hide the first.
read_paths='[.tool_input.file_path, .tool_input.notebook_path]
    | map(select(. != null))
    | if length > 0 and all(type == "string" and startswith("/")
        and (contains("\n") | not) and (contains("\u0000") | not))
      then .[] else error("bad path") end'
if ! paths=$(jq -r "${read_paths}" 2>/dev/null); then
    block "the plan state write guard could not read an absolute file path from the hook input."
fi
# Empty input gives jq nothing to fail on, so an empty result is refused too.
if [[ -z "${paths}" ]]; then
    block "the plan state write guard found no file path."
fi

while IFS= read -r path; do
    if ! resolved=$(resolve "${path}") || [[ "${resolved}" != /* ]]; then
        block "${path} cannot be resolved."
    fi
    if [[ "${resolved}" != "${project}"/* ]]; then
        block "${path} lies outside the project directory ${project}."
    fi
    relative="${resolved#"${project}"/}"
    # The docs directory is matched with case, as Linux names it.
    if [[ "${scope}" == docs-only && ! "${relative}" =~ ^[^/]+/docs/.+\.(md|txt)$ ]]; then
        block "${path} is not a Markdown or text file under <app>/docs, the only files this agent writes."
    fi
    # The protected names are compared without case,
    # because a case-insensitive file system opens the same file under another spelling.
    lower=$(printf '%s' "${relative}" | tr '[:upper:]' '[:lower:]')
    case "/${lower}/" in
        */.claude/* | */.git/* | */.idea/* | */.vscode/*)
            block "${path} lies in a directory that holds agent, git, or editor settings."
            ;;
    esac
    case "${lower}" in
        devtools/target/*)
            block "${path} lies under devtools/target, which holds the tool the agents run."
            ;;
    esac
    case "${lower##*/}" in
        plan_state.txt | plan_status.md)
            block "${path##*/} is written only by planstatemachine; run the tool instead."
            ;;
        claude.md | claude.local.md | .mcp.json | .envrc)
            block "${path##*/} holds Claude instructions or settings, which no agent edits."
            ;;
    esac
done <<<"${paths}"
exit 0
