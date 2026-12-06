#!/usr/bin/env bash
# PreToolUse guard for the Bash tool of the orchestrator, planner, and architect agents.
# Requirements: WFST-AR-00119 to WFST-AR-00122, WFST-AR-00124, WFST-AR-00125,
# WFST-AR-00128, WFST-AR-00129, WFST-AR-00133 to WFST-AR-00135, and WFST-AR-00137,
# in devtools/docs/REQUIREMENTS.md.
# Design: DD-013 in devtools/docs/DESIGN.md.
#
#   agent_bash_guard.sh <role>
#
# <role> is orchestrator, planner, or architect.
# The hook input is the JSON of the Bash tool request on standard input.
# The guard allows exactly one run of the workflow state tool `planstatemachine`,
# named by its absolute path, with arguments that no shell expands or chains.
# The architect may also read the committed requirements file with `git show`.
# Exit code 2 blocks the command; any other non-zero exit code would let the command run,
# so every failure path exits 2 to fail closed,
# and the hook commands in the agent frontmatter end in `|| exit 2`.

block() {
    echo "Blocked: $1" >&2
    exit 2
}

# Character classes such as [A-Za-z] match accented letters in some locales,
# and the C locale reads the command byte by byte,
# so every non-ASCII byte outside quotes is refused.
export LC_ALL=C

# Far above any real tool request,
# whose free text values hold at most 2000 characters each;
# the limit bounds the run time of the tokenizer below.
readonly MAX_COMMAND_BYTES=16384

role="${1:-}"
case "${role}" in
    orchestrator | planner | architect) ;;
    *) block "the agent Bash guard needs a role: orchestrator, planner, or architect." ;;
esac

if ! command -v jq >/dev/null 2>&1; then
    block "jq is not installed, so the agent Bash guard cannot check the command."
fi
# The x after the input keeps the trailing line feeds that command substitution strips.
hook_input=$(cat && printf x) || block "the agent Bash guard could not read the hook input."
hook_input="${hook_input%x}"

# In a `claude --agent orchestrator` session, the orchestrator frontmatter hooks also fire
# for the Bash requests of every subagent the orchestrator starts.
# Claude Code sets agent_id in the hook input only when the request comes from a subagent,
# so a request without agent_id is the orchestrator's own.
# A subagent request is left to the guards of that agent:
# the planner and the architect run this guard with their own role from their frontmatter,
# and the developer, tester, reviewer, and business analyst have no Bash guard by design.
# An unknown subagent type is refused, and a hook input without agent_id is checked
# as the orchestrator's, so a missing field fails closed.
if [[ "${role}" == orchestrator ]]; then
    read_sender='if type == "object" and has("agent_id") then (.agent_type // "") else "main" end'
    sender=$(printf '%s' "${hook_input}" | jq -r "${read_sender}" 2>/dev/null) ||
        block "the agent Bash guard could not read the sender from the hook input."
    case "${sender}" in
        main) ;;
        architect | business-analyst | developer | planner | reviewer | tester) exit 0 ;;
        *) block "the orchestrator guard does not know the subagent '$(printf '%q' "${sender}")'." ;;
    esac
fi

# jq refuses a command that is not a string or holds a NUL byte, which bash would drop.
# The x after the output keeps the trailing line feeds that command substitution strips,
# and is missing when jq fails.
read_command='.tool_input.command
    | if type == "string" and (contains("\u0000") | not) then . else error("bad command") end'
requested_command=$(printf '%s' "${hook_input}" | jq -j "${read_command}" 2>/dev/null && printf x)
if [[ "${requested_command}" != *x ]]; then
    block "the agent Bash guard could not read a command from the hook input."
fi
requested_command="${requested_command%x}"
if [[ -z "${requested_command}" ]]; then
    block "the agent Bash guard found no command."
fi
if ((${#requested_command} > MAX_COMMAND_BYTES)); then
    block "the command is longer than ${MAX_COMMAND_BYTES} bytes."
fi

# The architect reads the committed requirements file,
# to decide whether a requirement ID may change in place,
# see the Identifier changes rules of the requirements-writing skill.
# Bash regex anchors match the whole string,
# so a line feed or a shell operator fails the match.
requirements_read='^git show HEAD:[A-Za-z0-9_][A-Za-z0-9_/-]*/docs/REQUIREMENTS\.md$'
if [[ "${role}" == architect && "${requested_command}" =~ ${requirements_read} ]]; then
    exit 0
fi

project="${CLAUDE_PROJECT_DIR:-}"
if [[ "${project}" != /* ]]; then
    block "CLAUDE_PROJECT_DIR is not an absolute path, so the tool path cannot be checked."
fi
# The absolute path keeps the working directory from swapping in another program.
tool="${project%/}/devtools/target/release/planstatemachine"

# Splits the command into words the way bash and zsh both read them,
# and refuses anything either shell would expand, redirect, or chain.
# A word joins plain characters, single-quoted strings, and \' for an apostrophe.
# Inside single quotes both shells take every character literally, line feeds included.
# '=' is refused outside single quotes:
# bash with its keyword option moves a NAME=value word into the program environment,
# and the zsh options EQUALS and MAGIC_EQUAL_SUBST expand '=word' to a command path.
# A quote right after a closing quote is refused,
# because the zsh option RC_QUOTES reads it as an apostrophe.
words=()
word=""
in_word=false
after_quote=false
length=${#requested_command}
index=0
while ((index < length)); do
    char="${requested_command:index:1}"
    if [[ "${char}" == "'" ]]; then
        if [[ "${after_quote}" == true ]]; then
            block "a single quote right after a closing single quote."
        fi
        rest="${requested_command:index+1}"
        if [[ "${rest}" != *"'"* ]]; then
            block "an unclosed single quote."
        fi
        quoted="${rest%%"'"*}"
        word+="${quoted}"
        in_word=true
        after_quote=true
        index=$((index + ${#quoted} + 2))
        continue
    fi
    after_quote=false
    case "${char}" in
        "\\")
            if [[ "${requested_command:index+1:1}" != "'" ]]; then
                block "a backslash outside single quotes may only escape an apostrophe."
            fi
            word+="'"
            in_word=true
            index=$((index + 2))
            continue
            ;;
        " ")
            if [[ "${in_word}" == true ]]; then
                words+=("${word}")
                word=""
                in_word=false
            fi
            ;;
        [A-Za-z0-9_./:,+@%-])
            word+="${char}"
            in_word=true
            ;;
        *)
            block "the character '$(printf '%q' "${char}")' outside single quotes; quote text with single quotes."
            ;;
    esac
    index=$((index + 1))
done
if [[ "${in_word}" == true ]]; then
    words+=("${word}")
fi

if ((${#words[@]} == 0)) || [[ "${words[0]}" != "${tool}" ]]; then
    block "the ${role} may only run ${tool}."
fi

# The command words are the words before the first flag.
command_words=()
for word in "${words[@]:1}"; do
    [[ "${word}" == --* ]] && break
    command_words+=("${word}")
done
command_name="${command_words[*]}"

read_only='next|revision|report|task show|story show|answer find|question list|finding find|finding list'
# Each role may run only the changes its prompt assigns to it,
# so that no agent can pass a product owner gate on its own,
# WFST-AR-00124, WFST-AR-00135, and WFST-AR-00211:
# only the orchestrator records answers, and only the architect sets a requirement status.
# The orchestrator closes or reopens a security finding only on a product owner answer,
# WFST-AR-00212; that rests on its prompt, because the guard cannot see the answers.
case "${role}" in
    architect)
        own_changes='req status'
        ;;
    orchestrator)
        own_changes='task state|task update|answer record|finding record|finding close'
        own_changes+='|finding reopen|acceptance record'
        ;;
    planner)
        own_changes='story add|story defer|story retire|story bring-back|story reopen'
        own_changes+='|task add|task update|task state|question add|import'
        ;;
esac
if [[ ! "${command_name}" =~ ^(help|version|${read_only}|${own_changes})$ ]]; then
    block "the ${role} may only run read-only planstatemachine commands and: ${own_changes//|/, }."
fi

# The tool cannot tell which agent sent a change; the guard can,
# so --by must name the role.
# --app and --file name paths, which stay inside the project:
# the Bash tool keeps the working directory there,
# so a relative path without '..' cannot leave it, WFST-AR-00133.
for ((index = 1; index < ${#words[@]}; index++)); do
    if [[ "${words[index]}" == --app || "${words[index]}" == --file ]]; then
        value="${words[index + 1]:-}"
        if [[ -z "${value}" || "${value}" == /* || "${value}" == -* ]] ||
            [[ "/${value}/" == */../* ]]; then
            block "${words[index]} needs a relative path inside the project without '..'."
        fi
    fi
    if [[ "${words[index]}" == --by* ]]; then
        if [[ "${words[index]}" != --by || "${words[index + 1]:-}" != "${role}" ]]; then
            block "the ${role} must pass --by ${role}."
        fi
    fi
done

exit 0
