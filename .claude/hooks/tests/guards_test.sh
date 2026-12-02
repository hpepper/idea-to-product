#!/usr/bin/env bash
# Tests of the agent guard hooks, DD-013 in devtools/docs/DESIGN.md.
# Requirement: WFST-AR-00138,
# with cases for WFST-AR-00119 to WFST-AR-00122, WFST-AR-00124 to WFST-AR-00126,
# WFST-AR-00128 to WFST-AR-00135, and WFST-AR-00137.
#
#   .claude/hooks/tests/guards_test.sh
#
# Each case feeds a hook the JSON of one tool request and checks the exit status:
# 0 allows the request, 2 blocks it.
# Every allowed command then also runs through bash and zsh with several options,
# against a stub tool, which must receive exactly the words the guard checked.
# Exit status 0 when every case passes, 1 otherwise.
# Needs bash, jq, and GNU coreutils; zsh is optional,
# and its part is skipped with a notice when zsh is missing, except in CI, where it fails.
set -euo pipefail

hooks="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
project="/work/project"
tool="${project}/devtools/target/release/planstatemachine"
bash_path="$(command -v bash)"
failures=0
cases=0
# Holds the file trees of the write guard and frontmatter cases; removed on exit.
temp="$(mktemp -d)"
trap 'rm -rf -- "${temp}"' EXIT

# Runs a hook with one request and compares the exit status with the expected one.
#   check <expected status> <hook and arguments> -- <JSON>
check() {
    local expected="$1"
    shift
    local hook=()
    while [[ "$1" != "--" ]]; do
        hook+=("$1")
        shift
    done
    local input="$2"
    local status=0
    CLAUDE_PROJECT_DIR="${project}" bash "${hooks}/${hook[0]}" "${hook[@]:1}" \
        <<<"${input}" >/dev/null 2>&1 || status=$?
    cases=$((cases + 1))
    if [[ "${status}" != "${expected}" ]]; then
        failures=$((failures + 1))
        printf 'FAIL: %s expected %s, got %s: %s\n' "${hook[*]}" "${expected}" "${status}" "${input}"
    fi
}

# The JSON of a Bash request, with the command encoded by jq.
bash_request() {
    jq -cn --arg command "$1" '{tool_name: "Bash", tool_input: {command: $command}}'
}

# The commands of the allowed cases, for the shell differential section at the end.
allowed_commands=()

allowed() {
    local role="$1"
    check 0 agent_bash_guard.sh "${role}" -- "$(bash_request "$2")"
    allowed_commands+=("$2")
}

blocked() {
    local role="$1"
    check 2 agent_bash_guard.sh "${role}" -- "$(bash_request "$2")"
}

write_request() {
    jq -cn --arg tool "$1" --arg key "$2" --arg path "$3" \
        '{tool_name: $tool, tool_input: {($key): $path}}'
}

# Prints a hook input with each @project@ replaced by the test project directory.
in_project() {
    printf '%s' "${1//@project@/${project}}"
}

# Allowed tool runs.
for role in orchestrator planner; do
    allowed "${role}" "${tool} next --app gui_editor"
    allowed "${role}" "${tool} revision --app gui_editor"
    allowed "${role}" "${tool} help"
    allowed "${role}" "${tool} version"
    allowed "${role}" "${tool}  task show  --id Task-1 --app gui_editor"
    allowed "${role}" "${tool} task state --id Task-1 --to done --request ${role}-r7 --by ${role} --app gui_editor"
    allowed "${role}" "${tool} task state --id Task-1 --to waiting --reason 'Waits for the product owner' --request ${role}-r8 --by ${role} --app gui_editor"
    allowed "${role}" "${tool} task show --id '' --app gui_editor"
    allowed "${role}" "${tool} task show --id Task-1 --app ./gui_editor/"
done
allowed architect "${tool} req status --id GEDT-FR-00012 --status approved --request architect-r3 --by architect --app gui_editor"
allowed architect "${tool} revision --app gui_editor"
allowed architect "${tool} next --app gui_editor"
allowed architect "${tool} task show --id Task-1 --app gui_editor"
allowed architect "${tool} help"
allowed planner "'${tool}' next --app gui_editor"
allowed architect "git show HEAD:gui_editor/docs/REQUIREMENTS.md"
allowed orchestrator "${tool} answer record --item plan --agent orchestrator --question 'Approve the plan?' --answer 'Yes, it'\''s fine.' --request orchestrator-r9 --by orchestrator --app gui_editor"
allowed orchestrator "${tool} answer record --item plan --agent orchestrator --question 'Why?' --answer 'Line one.
Line two; with \$HOME, \`date\`, | and > kept literal.' --request orchestrator-r10 --by orchestrator --app gui_editor"
allowed planner "${tool} import --file gui_editor/docs/plan_import.txt --request planner-r0 --by planner --app gui_editor"
allowed planner "${tool} task add --id Task-1 --story Story-1 --kind story --increment MVP --done-when FEAT-STORY-00001-Criterion-1 --covers GEDT-FR-00012 --request planner-r1 --by planner --app gui_editor"

# Each role runs only its own changes, so that no agent passes a product owner gate alone,
# WFST-AR-00124, WFST-AR-00134, and WFST-AR-00135.
# The three lists are read through an indirect name below.
# shellcheck disable=SC2034
orchestrator_changes=("task state" "task update" "answer record" "finding record" "acceptance record")
# shellcheck disable=SC2034
planner_changes=("story add" "story defer" "story retire" "story bring-back" "story reopen"
    "task add" "task update" "task state" "question add" "import")
# shellcheck disable=SC2034
architect_changes=("req status")
all_changes=("story add" "story defer" "story retire" "story bring-back" "story reopen"
    "task add" "task update" "task state" "acceptance record" "question add" "answer record"
    "req status" "finding record" "finding close" "finding reopen" "import")
for role in orchestrator planner architect; do
    own_name="${role}_changes[@]"
    own=("${!own_name}")
    for command in "${all_changes[@]}"; do
        text="${tool} ${command} --id Task-1 --request ${role}-r1 --by ${role} --app gui_editor"
        is_own=false
        for own_command in "${own[@]}"; do
            [[ "${own_command}" == "${command}" ]] && is_own=true
        done
        if [[ "${is_own}" == true ]]; then
            allowed "${role}" "${text}"
        else
            blocked "${role}" "${text}"
        fi
    done
done
blocked planner "${tool} answer record --item plan --agent planner --question 'Approve the plan?' --answer approve --approves-plan --request planner-r9 --by planner --app gui_editor"
blocked planner "${tool} req status --id GEDT-FR-00012 --status approved --request planner-r3 --by planner --app gui_editor"
blocked orchestrator "${tool} req status --id GEDT-FR-00012 --status approved --request orchestrator-r3 --by orchestrator --app gui_editor"

# Another program, or the tool by another path.
for role in orchestrator planner architect; do
    blocked "${role}" "ls"
    blocked "${role}" ""
    blocked "${role}" "planstatemachine next --app gui_editor"
    blocked "${role}" "devtools/target/release/planstatemachine next --app gui_editor"
    blocked "${role}" "./devtools/target/release/planstatemachine next --app gui_editor"
    blocked "${role}" "${project}/devtools/target/debug/planstatemachine next --app gui_editor"
    blocked "${role}" "${project}/devtools/target/release/planstatemachine2 next --app gui_editor"
    blocked "${role}" "${project}/../project/devtools/target/release/planstatemachine next --app gui_editor"
    blocked "${role}" "env ${tool} next --app gui_editor"
    blocked "${role}" "bash -c '${tool} next --app gui_editor'"
done
blocked orchestrator "git show HEAD:gui_editor/docs/REQUIREMENTS.md"
blocked planner "git show HEAD:gui_editor/docs/REQUIREMENTS.md"
blocked architect "git show HEAD:gui_editor/docs/REQUIREMENTS.md; ls"
blocked architect "git show HEAD:../docs/REQUIREMENTS.md"

# Shell syntax outside single quotes: chaining, expansion, redirection, globs, comments.
# The tildes are meant literally: the guard must refuse them.
# shellcheck disable=SC2088
for suffix in \
    "; ls" "&& ls" "& ls" "|| ls" "| cat" "> out.txt" "< in.txt" "2>&1" \
    "\$(ls)" "\`ls\`" "\$HOME" "\${HOME}" "*" "?" "[a]" "{a,b}" "~" "~/x" \
    "# comment" "!!" "\"quoted\"" "(ls)" "\\n" "\\ " "=ls" "--text =ls"; do
    blocked planner "${tool} next --app gui_editor ${suffix}"
done
blocked planner "${tool} next --app gui_editor
ls"
blocked planner "${tool} next --app	gui_editor"
blocked planner "${tool} next --app gui_editor --text 'unclosed"
blocked planner "${tool} next --app gui_editor --text 'a'\\''b"
blocked planner "${tool} next --app gui_editor --text 'a'\\"
blocked planner "${tool} next --app gui_editor --text $'a'"
blocked planner "${tool} next --app gui_editor --text 'é'é"

# --by must name the agent itself.
blocked orchestrator "${tool} task state --id Task-1 --to done --request planner-r7 --by planner --app gui_editor"
blocked planner "${tool} task state --id Task-1 --to done --request planner-r7 --by orchestrator --app gui_editor"
blocked planner "${tool} task state --id Task-1 --to done --request planner-r7 --by --app gui_editor"
blocked planner "${tool} task state --id Task-1 --to done --request planner-r7 --app gui_editor --by"
blocked planner "${tool} task state --id Task-1 --to done --request planner-r7 --by=planner --app gui_editor"
blocked planner "${tool} task state --id Task-1 --to done --request planner-r7 --by planner --by developer --app gui_editor"
blocked planner "${tool} task state --id Task-1 --to done --request planner-r7 --by 'planner ' --app gui_editor"
blocked architect "${tool} req status --id GEDT-FR-00012 --status approved --request architect-r3 --by planner --app gui_editor"

# The architect may run only read-only commands and req status.
for command in "task state --id Task-1 --to done" "story add --id Story-1 --increment MVP" \
    "import --file x" "answer record --item plan" "finding record --item Task-1" "req" "req status2" \
    "help task state" "--help" "--version" ""; do
    blocked architect "${tool} ${command} --request architect-r1 --by architect --app gui_editor"
done
# Every role gets the plain help only.
for role in orchestrator planner architect; do
    blocked "${role}" "${tool} help task state"
    blocked "${role}" "${tool} --help"
done

# The orchestrator guard checks only the orchestrator's own requests, WFST-AR-00137.
# In `claude --agent orchestrator` the orchestrator frontmatter hook also fires for subagents,
# whose hook input holds agent_id and agent_type; the main thread has no agent_id.
subagent_request() {
    jq -cn --arg command "$1" --arg type "$2" \
        '{tool_name: "Bash", tool_input: {command: $command}, agent_id: "agent-1", agent_type: $type}'
}
for agent in architect business-analyst developer planner reviewer tester; do
    check 0 agent_bash_guard.sh orchestrator -- "$(subagent_request "cargo test" "${agent}")"
done
# agent_type alone, without agent_id, is the main thread of an --agent session.
check 2 agent_bash_guard.sh orchestrator -- \
    "$(jq -cn '{tool_name: "Bash", tool_input: {command: "cargo test"}, agent_type: "orchestrator"}')"
check 2 agent_bash_guard.sh orchestrator -- \
    "$(jq -cn '{tool_name: "Bash", tool_input: {command: "cargo test"}, agent_type: "developer"}')"
for agent in "" orchestrator general-purpose "developer " Developer; do
    check 2 agent_bash_guard.sh orchestrator -- "$(subagent_request "cargo test" "${agent}")"
done
check 2 agent_bash_guard.sh orchestrator -- \
    "$(jq -cn '{tool_name: "Bash", tool_input: {command: "cargo test"}, agent_id: "agent-1"}')"
check 2 agent_bash_guard.sh orchestrator -- \
    "$(jq -cn '{tool_name: "Bash", tool_input: {command: "cargo test"}, agent_id: "agent-1", agent_type: 7}')"
# The planner and architect guards still check their own requests inside a subagent.
check 2 agent_bash_guard.sh planner -- "$(subagent_request "cargo test" planner)"
check 2 agent_bash_guard.sh architect -- "$(subagent_request "cargo test" architect)"
check 0 agent_bash_guard.sh planner -- "$(subagent_request "${tool} next --app gui_editor" planner)"
check 2 agent_bash_guard.sh planner -- \
    "$(subagent_request "${tool} task state --id Task-1 --to done --request planner-r1 --by orchestrator --app gui_editor" planner)"
check 2 agent_bash_guard.sh orchestrator -- "not json"
check 2 agent_bash_guard.sh orchestrator -- '"agent_id"'

# A missing or malformed hook environment fails closed.
check 2 agent_bash_guard.sh -- "$(bash_request "${tool} next --app gui_editor")"
check 2 agent_bash_guard.sh developer -- "$(bash_request "${tool} next --app gui_editor")"
check 2 agent_bash_guard.sh planner -- "not json"
check 2 agent_bash_guard.sh planner -- '{"tool_input": {}}'
status=0
CLAUDE_PROJECT_DIR="" bash "${hooks}/agent_bash_guard.sh" planner \
    <<<"$(bash_request "/devtools/target/release/planstatemachine next --app gui_editor")" \
    >/dev/null 2>&1 || status=$?
cases=$((cases + 1))
if [[ "${status}" != 2 ]]; then
    failures=$((failures + 1))
    echo "FAIL: an empty CLAUDE_PROJECT_DIR is not blocked"
fi
status=0
CLAUDE_PROJECT_DIR="work/project" bash "${hooks}/agent_bash_guard.sh" planner \
    <<<"$(bash_request "work/project/devtools/target/release/planstatemachine next --app gui_editor")" \
    >/dev/null 2>&1 || status=$?
cases=$((cases + 1))
if [[ "${status}" != 2 ]]; then
    failures=$((failures + 1))
    echo "FAIL: a relative CLAUDE_PROJECT_DIR is not blocked"
fi
status=0
PATH="/nonexistent" CLAUDE_PROJECT_DIR="${project}" "${bash_path}" "${hooks}/agent_bash_guard.sh" planner \
    <<<"$(bash_request "${tool} next --app gui_editor")" >/dev/null 2>&1 || status=$?
cases=$((cases + 1))
if [[ "${status}" != 2 ]]; then
    failures=$((failures + 1))
    echo "FAIL: a missing jq is not blocked"
fi

# '=' outside single quotes, WFST-AR-00122.
# zsh EQUALS and MAGIC_EQUAL_SUBST and bash 'set -k' read '=' outside quotes,
# so the guard refuses it anywhere in a word; inside single quotes it is plain text.
for text in "=ls" "''=ls" "''''=ls" "\\'=ls" "x''=ls" "a=b" "a=b=c" "a=x:x" "a='=ls'" "a=\\'=ls" \
    "'a'=b" "--by=planner" "--app=gui_editor" "a=" "x:=ls" "a==b"; do
    blocked planner "${tool} next --app gui_editor --text ${text}"
done
blocked planner "${tool} answer record --item plan --answer ''=ls --request planner-r1 --by planner --app gui_editor"
blocked planner "FOO=bar ${tool} next --app gui_editor"
blocked planner "${tool} next --app gui_editor FOO=bar"
for text in "'=ls'" "'a=b'" "'a==b'" "'x:=ls'" "'a=:=ls'" "a'=b'" "'=='"; do
    allowed planner "${tool} next --app gui_editor --text ${text}"
done
# A quote right after a closing quote is refused for zsh RC_QUOTES, WFST-AR-00122.
blocked planner "${tool} next --app gui_editor --text '''=ls'"
allowed planner "${tool} next --app gui_editor --text %1 @x +x x:x x,y"
allowed planner "${tool} next --app gui_editor --text ''"
allowed planner "${tool}'' next --app gui_editor"
allowed planner "  ${tool}  next --app gui_editor  "
blocked planner "'' ${tool} next --app gui_editor"
blocked planner "${tool}'x' next --app gui_editor"

# Control characters and bytes outside 7-bit ASCII, WFST-AR-00122.
# The guard reads the command byte by byte, so each byte outside quotes is a character.
for byte in '\r' '\v' '\f' '\x01' '\x7f' '\xc3\xa9' '\xc2\xa0' '\xff'; do
    blocked planner "${tool} next --app gui_editor$(printf %b "${byte}")"
    blocked planner "${tool} next --app$(printf %b "${byte}")gui_editor"
done
allowed planner "${tool} next --app gui_editor --text '$(printf 'a\r\x01\x7f\xff\xc3b')'"
allowed planner "${tool} next --app gui_editor --text 'é ü 中'"
# A line feed outside quotes is refused even at the end, where a shell would ignore it.
blocked planner "${tool} next --app gui_editor
"
blocked planner "${tool} next --app gui_editor

"
# jq writes a NUL byte for \u0000, which bash would drop from the command it checks.
check 2 agent_bash_guard.sh planner -- \
    "{\"tool_input\": {\"command\": \"${tool} next --app gui_editor\\u0000\"}}"
check 2 agent_bash_guard.sh planner -- \
    "{\"tool_input\": {\"command\": \"${tool} next --app gui_editor\\u0000; ls\"}}"
blocked planner "${tool} next --app gui_editor $(printf 'x%.0s' {1..2000});ls"
# Every trailing line feed is checked, WFST-AR-00129.
blocked planner "${tool} next --app gui_editor --text 'a'
"
allowed planner "${tool} next --app gui_editor --text 'a

'"

# Shapes that a zsh option would expand, WFST-AR-00122.
# MAGIC_EQUAL_SUBST expands '=' after '=' or ':=' in the value of a word like a=b,
# also with empty quotes in between; RC_QUOTES reads '' inside quotes as an apostrophe.
for text in "a==ls" "a=b==ls" "a=''=ls" "a=''''=ls" "a=:=ls" "a=x:=ls" "a=x,y:=ls" "--app=gui:=ls" \
    "a=:''=ls" "a=x:''=ls" "a='':=ls" "x:=ls" "--text=a,b:=ls" "'a''b'" "'a'''" "'a'''b'" \
    "a=b=c" "a=x:x" "a='':x" "a=x:\\'=ls" "a=:'x'=ls" "a=x:'='ls" "a=b,c=d"; do
    blocked planner "${tool} next --app gui_editor --text ${text}"
done
for text in "'a=b=c'" "'a=x:x'" "'a'\\''b'" "x:x" "'a=x:'\\''=ls'" "'a=:'x'=ls'" "a,b:c"; do
    allowed planner "${tool} next --app gui_editor --text ${text}"
done

# The length limit of 16384 bytes, WFST-AR-00128, and the run time at the limit.
# Prints a planner command of exactly <bytes> bytes that repeats <unit> and pads with 'a'.
sized_command() {
    local bytes="$1" unit="$2" LC_ALL=C
    local text="${tool} next --app gui_editor --text "
    while ((${#text} + ${#unit} <= bytes)); do
        text+="${unit}"
    done
    while ((${#text} < bytes)); do
        text+="a"
    done
    printf '%s' "${text}"
}

# The slowest shape at the limit, a run of '' and a letter,
# took about 1.1 s on a developer machine;
# 5 s leaves CI runners a margin of more than four times.
max_guard_microseconds=5000000

# Runs the planner guard with one request as one case,
# which passes when the status is the expected one and the run takes at most 5 s.
#   check_timed <expected status> <JSON>
check_timed() {
    local expected="$1" input="$2" start elapsed status=0
    start="${EPOCHREALTIME/[.,]/}"
    CLAUDE_PROJECT_DIR="${project}" bash "${hooks}/agent_bash_guard.sh" planner \
        <<<"${input}" >/dev/null 2>&1 || status=$?
    elapsed=$((${EPOCHREALTIME/[.,]/} - start))
    cases=$((cases + 1))
    if [[ "${status}" != "${expected}" ]] || ((elapsed > max_guard_microseconds)); then
        failures=$((failures + 1))
        printf 'FAIL: timed planner request expected %s within %s us, got %s after %s us: %.200s\n' \
            "${expected}" "${max_guard_microseconds}" "${status}" "${elapsed}" "${input}"
    fi
}

for unit in a "''x" "'a'b" "\\'" "a " "--by planner " "'a b'c" "x:" "'x' "; do
    check_timed 0 "$(bash_request "$(sized_command 16384 "${unit}")")"
    check_timed 2 "$(bash_request "$(sized_command 16385 "${unit}")")"
done
# The limit counts bytes, so a two-byte letter in quotes counts twice.
quoted_letters="$(printf 'é%.0s' {1..8150})"
blocked planner "${tool} next --app gui_editor --text '${quoted_letters}'"
allowed planner "${tool} next --app gui_editor --text '${quoted_letters:0:8100}'"
# A command far over the limit is refused before the tokenizer, so it is refused fast,
# and a refused character at its end does not matter.
big="$(sized_command 1048576 a)"
check_timed 2 "{\"tool_input\": {\"command\": \"${big}\"}}"
check_timed 2 "{\"tool_input\": {\"command\": \"${big:0:16380}; ls\"}}"
check 0 agent_bash_guard.sh planner -- "{\"tool_input\": {\"command\": \"${big:0:16384}\"}}"
check 2 agent_bash_guard.sh planner -- "{\"tool_input\": {\"command\": \"${big:0:16384}\\n\"}}"

# JSON edge cases of the hook input, WFST-AR-00120 and WFST-AR-00121.
for value in 1 true false null '[]' '{}' "[\"${tool} next --app gui_editor\"]" \
    "{\"command\": \"${tool} next --app gui_editor\"}"; do
    check 2 agent_bash_guard.sh planner -- "{\"tool_input\": {\"command\": ${value}}}"
done
check 2 agent_bash_guard.sh planner -- '{}'
check 2 agent_bash_guard.sh planner -- '[]'
check 2 agent_bash_guard.sh planner -- ''
check 2 agent_bash_guard.sh planner -- '{"tool_input": {"command": "ls"'
check 2 agent_bash_guard.sh planner -- \
    "{\"tool_input\": {\"command\": \"${tool} next --app gui_editor\", \"command\": \"ls\"}}"
check 2 agent_bash_guard.sh planner -- \
    "{\"tool_input\": {\"command\": \"${tool} next --app gui_editor\"}} {\"tool_input\": {\"command\": \"; ls\"}}"
check 2 agent_bash_guard.sh planner -- \
    "{\"tool_input\": {\"command\": \"${tool} next --app gui_editor\\u003b ls\"}}"
check 2 agent_bash_guard.sh planner -- \
    "{\"tool_input\": {\"command\": \"${tool} next --app gui_editor\\nls\"}}"
check 0 agent_bash_guard.sh planner -- \
    "{\"tool_input\": {\"command\": \"${tool} next --text \\u0027a b\\u0027 --app gui_editor\"}}"
check 2 agent_bash_guard.sh planner -- \
    "{\"tool_input\": {\"command\": \"${tool} next --text \\u0027a b --app gui_editor\"}}"

# Roles and project directories, WFST-AR-00120 and WFST-AR-00121.
for role in Planner "planner " "" architect2 developer; do
    check 2 agent_bash_guard.sh "${role}" -- "$(bash_request "${tool} next --app gui_editor")"
done
for project_dir in "${project}/" "/"; do
    status=0
    CLAUDE_PROJECT_DIR="${project_dir}" bash "${hooks}/agent_bash_guard.sh" planner \
        <<<"$(bash_request "${project_dir%/}/devtools/target/release/planstatemachine next --app gui_editor")" \
        >/dev/null 2>&1 || status=$?
    cases=$((cases + 1))
    if [[ "${status}" != 0 ]]; then
        failures=$((failures + 1))
        echo "FAIL: the tool under CLAUDE_PROJECT_DIR ${project_dir} is not allowed"
    fi
done
blocked planner "${project}//devtools/target/release/planstatemachine next --app gui_editor"
blocked planner "${project}/devtools/target/release/./planstatemachine next --app gui_editor"
blocked planner "${project}/devtools/target/release/planstatemachine/ next --app gui_editor"
blocked planner "${project}/Devtools/target/release/planstatemachine next --app gui_editor"
blocked planner "${tool}
${tool} next --app gui_editor"

# The architect reads the committed requirements file and nothing else with git,
# WFST-AR-00124.
allowed architect "git show HEAD:devtools/docs/REQUIREMENTS.md"
allowed architect "git show HEAD:gui_editor/sub-app/docs/REQUIREMENTS.md"
for command in "git show HEAD:gui_editor/docs/REQUIREMENTS.md
ls" "git show HEAD:gui_editor/docs/REQUIREMENTS.md
" " git show HEAD:gui_editor/docs/REQUIREMENTS.md" "git  show HEAD:gui_editor/docs/REQUIREMENTS.md" \
    "git show HEAD:gui_editor/docs/REQUIREMENTS.mdx" "git show HEAD:/docs/REQUIREMENTS.md" \
    "git show HEAD:gui_editor/docs/REQUIREMENTS.md --output=x" "git show HEAD~1:gui_editor/docs/REQUIREMENTS.md" \
    "git show 'HEAD:gui_editor/docs/REQUIREMENTS.md'" "git show HEAD:gui_editor/docs/DESIGN.md" \
    "git show HEAD:gui_editor/docs/REQUIREMENTS.md:x" "git show HEAD:-c/docs/REQUIREMENTS.md" \
    "git show HEAD:gui_editor/docs/REQUIREMENTS.md >x" "git -c core.pager=x show HEAD:gui_editor/docs/REQUIREMENTS.md" \
    "git show HEAD:gui_editor/docs/REQUIREMENTS\$x.md" "git show HEAD:gui_editor/docs/REQUIREMENTSamd"; do
    blocked architect "${command}"
done

# The architect command names, WFST-AR-00124: every read-only command and req status pass,
# every other command that changes the state is refused.
for command in "report --app gui_editor" "story show --id Story-1 --app gui_editor" \
    "answer find --item plan --app gui_editor" "question list --app gui_editor" \
    "finding find --item Task-1 --app gui_editor" "finding list --app gui_editor" "version"; do
    allowed architect "${tool} ${command}"
done
for command in "story defer" "story retire" "story bring-back" "story reopen" "task add" "task update" \
    "acceptance record" "question add" "finding close" "finding reopen" "'req status'x" \
    "'req
status'" "req status extra" "next task state" "'next
'" "REQ STATUS" "req  status2"; do
    blocked architect "${tool} ${command} --id Story-1 --request architect-r1 --by architect --app gui_editor"
done

# --by binds to the role whatever the quoting, WFST-AR-00125.
allowed planner "${tool} task state --id Task-1 --to done --request planner-r7 --by 'planner' --app gui_editor"
allowed planner "${tool} task state --id Task-1 --to done --request planner-r7 '--by' planner --app gui_editor"
blocked planner "${tool} task state --id Task-1 --to done --request planner-r7 '--by' developer --app gui_editor"
blocked planner "${tool} task state --id Task-1 --to done --request planner-r7 --'by' developer --app gui_editor"
blocked planner "${tool} task state --id Task-1 --to done --request planner-r7 --by planner'' --by '' --app gui_editor"
blocked planner "${tool} task state --id Task-1 --to done --request planner-r7 --by Planner --app gui_editor"
blocked planner "${tool} task state --id Task-1 --to done --request planner-r7 --by 'planner
' --app gui_editor"
blocked planner "${tool} task state --id Task-1 --to done --request planner-r7 --by p\\'lanner --app gui_editor"
blocked planner "${tool} task state --id Task-1 --to done --request planner-r7 --byx planner --by developer --app gui_editor"
blocked orchestrator "${tool} task state --id Task-1 --to done --request planner-r7 --by architect --app gui_editor"
blocked architect "${tool} req status --id GEDT-FR-00012 --status approved --request architect-r3 --by orchestrator --app gui_editor"

# The plan state write guard.
for tool_name in Write Edit; do
    for path in "${project}/gui_editor/docs/PLAN_STATE.txt" "${project}/gui_editor/docs/PLAN_STATUS.md" \
        "PLAN_STATE.txt" "${project}/docs/plan_state.TXT" "${project}/docs/Plan_Status.md"; do
        check 2 plan_state_write_guard.sh -- "$(write_request "${tool_name}" file_path "${path}")"
    done
    for path in "${project}/gui_editor/docs/PLAN.md" "${project}/docs/PLAN_STATE.txt.md" "${project}/docs/REQUIREMENTS.md" \
        "${project}/PLAN_STATE.txt/notes.md" "${project}/docs/OLD_PLAN_STATE.txt"; do
        check 0 plan_state_write_guard.sh -- "$(write_request "${tool_name}" file_path "${path}")"
    done
done
check 2 plan_state_write_guard.sh -- "$(write_request NotebookEdit notebook_path "${project}/docs/PLAN_STATE.txt")"
check 0 plan_state_write_guard.sh -- "$(write_request NotebookEdit notebook_path "${project}/docs/notes.ipynb")"
check 2 plan_state_write_guard.sh -- '{"tool_input": {}}'
check 2 plan_state_write_guard.sh -- "not json"

# More paths and inputs of the plan state write guard, WFST-AR-00126.
for tool_name in Write Edit NotebookEdit; do
    for path in "docs/PLAN_STATE.txt" "${project}/docs/./PLAN_STATE.txt" "${project}/docs/../docs/PLAN_STATUS.md" \
        "${project}//docs//PLAN_STATUS.md" "${project}/PLAN_STATE.txt/../PLAN_STATE.txt" "${project}/docs/PLAN_STATUS.MD"; do
        check 2 plan_state_write_guard.sh -- "$(write_request "${tool_name}" file_path "${path}")"
        check 2 plan_state_write_guard.sh -- "$(write_request "${tool_name}" notebook_path "${path}")"
    done
done
check 2 plan_state_write_guard.sh -- "$(in_project '{"tool_input": {"file_path": "@project@/docs/PLAN_STATE.txt\n"}}')"
check 2 plan_state_write_guard.sh -- "$(in_project '{"tool_input": {"file_path": "@project@/docs/PLAN_STATE.txt"}}')"
check 2 plan_state_write_guard.sh -- '{"tool_input": {"file_path": ""}}'
check 2 plan_state_write_guard.sh -- '{"tool_input": {"file_path": null}}'
check 2 plan_state_write_guard.sh -- '{}'
check 2 plan_state_write_guard.sh -- ''
# A request that names both keys is checked for the path the tool writes.
check 2 plan_state_write_guard.sh -- \
    "$(jq -cn --arg a "${project}/docs/notes.md" --arg b "${project}/docs/PLAN_STATE.txt" \
        '{tool_name: "NotebookEdit", tool_input: {file_path: $a, notebook_path: $b}}')"
check 2 plan_state_write_guard.sh -- \
    "$(jq -cn --arg a "${project}/docs/PLAN_STATE.txt" --arg b "${project}/docs/notes.ipynb" \
        '{tool_name: "Edit", tool_input: {file_path: $a, notebook_path: $b}}')"
status=0
PATH="/nonexistent" CLAUDE_PROJECT_DIR="${project}" "${bash_path}" "${hooks}/plan_state_write_guard.sh" \
    <<<"$(write_request Write file_path "${project}/docs/notes.md")" >/dev/null 2>&1 || status=$?
cases=$((cases + 1))
if [[ "${status}" != 2 ]]; then
    failures=$((failures + 1))
    echo "FAIL: a missing jq is not blocked by the plan state write guard"
fi

# The guards, the Claude settings and instructions, and the tool build, WFST-AR-00126.
# A path that reaches devtools/target through '.', '//', or '..' names the same file.
for tool_name in Write Edit NotebookEdit; do
    for key in file_path notebook_path; do
        for path in "${project}/.claude/hooks/agent_bash_guard.sh" "${project}/.claude/agents/planner.md" \
            "${project}/.claude/settings.local.json" "${project}/.claude" "${project}/.Claude/hooks/x.sh" \
            "${project}/x/../.claude/x" "${project}/./.claude/x" "${project}//.claude//x" \
            "${project}/CLAUDE.md" "${project}/gui_editor/claude.MD" \
            "${project}/devtools/target/release/planstatemachine" "${project}/devtools/target/x" \
            "${project}/devtools/TARGET/release/planstatemachine" "${project}/Devtools/target/debug/x" \
            "${project}/devtools/target/release/deps/planstatemachine-0123" \
            "${project}/devtools/./target/release/planstatemachine" \
            "${project}/devtools//target/release/planstatemachine" \
            "${project}/devtools/src/../target/release/planstatemachine" \
            "${project}/devtools/target/./release/x"; do
            check 2 plan_state_write_guard.sh -- "$(write_request "${tool_name}" "${key}" "${path}")"
        done
        for path in "${project}/claude/x.md" "${project}/.claude_old/x" "${project}/x.claude/y" \
            "${project}/CLAUDE.md.bak" "${project}/NOT_CLAUDE.md" "${project}/devtools/target.md" \
            "${project}/devtools/targets/x" "${project}/devtools/src/target/x" "${project}/docs/target/x" \
            "${project}/devtools/src/main.rs"; do
            check 0 plan_state_write_guard.sh -- "$(write_request "${tool_name}" "${key}" "${path}")"
        done
    done
done

check 2 plan_state_write_guard.sh -- \
    "$(in_project '{"tool_input": {"file_path": "@project@/docs/notes.md\n@project@/docs/PLAN_STATE.txt"}}')"
check 2 plan_state_write_guard.sh -- "$(in_project '{"tool_input": {"file_path": "@project@/docs/notes.md\n"}}')"
check 2 plan_state_write_guard.sh -- "$(in_project '{"tool_input": {"file_path": "@project@/docs/notes.md\u0000"}}')"
check 2 plan_state_write_guard.sh -- '{"tool_input": {"file_path": 1}}'
check 2 plan_state_write_guard.sh -- "$(in_project '{"tool_input": {"file_path": ["@project@/docs/notes.md"]}}')"
check 2 plan_state_write_guard.sh -- \
    "$(in_project '{"tool_input": {"file_path": "@project@/docs/notes.md", "notebook_path": ""}}')"
check 2 plan_state_write_guard.sh -- \
    "$(in_project '{"tool_input": {"file_path": "@project@/docs/notes.md", "notebook_path": 1}}')"
check 2 plan_state_write_guard.sh -- \
    "$(in_project '{"tool_input": {"file_path": "@project@/docs/notes.md", "notebook_path": "docs/x.ipynb"}}')"
check 0 plan_state_write_guard.sh -- \
    "$(in_project '{"tool_input": {"file_path": null, "notebook_path": "@project@/docs/x.ipynb"}}')"
check 0 plan_state_write_guard.sh -- \
    "$(in_project '{"tool_input": {"file_path": "@project@/docs/a.md", "notebook_path": "@project@/docs/b.ipynb"}}')"
check 2 plan_state_write_guard.sh -- \
    "$(in_project '{"tool_input": {"file_path": "@project@/docs/a.md"}} {"tool_input": {"file_path": "@project@/.claude/x"}}')"

# Resolution against a real project tree, WFST-AR-00126, WFST-AR-00130, and WFST-AR-00131.
# The tree holds symbolic links that lead into protected directories,
# or out of the project,
# and the project is also reached through a symbolic link.
real="${temp}/real/project"
mkdir -p "${real}/docs/a/b" "${real}/.claude/hooks" "${real}/devtools/target/release" "${real}/src" \
    "${temp}/outside" "${temp}/real/project2"
touch "${real}/docs/notes.md" "${real}/docs/PLAN_STATE.txt"
ln -s ../.claude "${real}/docs/to_claude"
ln -s ../.claude/hooks/new_guard.sh "${real}/docs/dangling_into_claude"
ln -s "${temp}/outside" "${real}/docs/to_outside"
ln -s chain_two "${real}/docs/chain_one"
ln -s ../.claude/hooks "${real}/docs/chain_two"
ln -s PLAN_STATE.txt "${real}/docs/state_alias.md"
ln -s ../devtools/target "${real}/src/build"
ln -s a/b "${real}/docs/deep"
ln -s "${real}/docs" "${real}/docs/a/b/back"
ln -s real/project "${temp}/linked_project"

# Runs the write guard with a Write request for one path under one project directory;
# an empty project directory unsets CLAUDE_PROJECT_DIR.
#   check_write <expected status> <project directory> <path>
check_write() {
    local expected="$1" project_dir="$2" path="$3"
    local input status=0
    input="$(write_request Write file_path "${path}")"
    if [[ -n "${project_dir}" ]]; then
        CLAUDE_PROJECT_DIR="${project_dir}" bash "${hooks}/plan_state_write_guard.sh" <<<"${input}" \
            >/dev/null 2>&1 || status=$?
    else
        env -u CLAUDE_PROJECT_DIR bash "${hooks}/plan_state_write_guard.sh" <<<"${input}" \
            >/dev/null 2>&1 || status=$?
    fi
    cases=$((cases + 1))
    if [[ "${status}" != "${expected}" ]]; then
        failures=$((failures + 1))
        printf 'FAIL: write guard with CLAUDE_PROJECT_DIR=%s expected %s, got %s: %s\n' \
            "${project_dir:-(unset)}" "${expected}" "${status}" "${path}"
    fi
}

# Outside the project, also when the path starts with the project path as a prefix.
for path in "${HOME}/.zshenv" "/home/u/.zshenv" "/etc/x" "/tmp/x" "${real}2/x" "${temp}/real/project2/x" \
    "${real}/../project2/x" "${real}/docs/../../outside/x" "${real}/.." "${real}" "${real}/" "${real}/." \
    "${real}/docs/to_outside/x" "${real}/docs/to_outside" "${temp}/outside/x" "/" "/.." \
    "/proc/self/root${HOME}/.zshenv"; do
    check_write 2 "${real}" "${path}"
done
# Relative paths are refused, whatever they name.
# The tildes are meant literally: the guard must refuse them.
# shellcheck disable=SC2088
for path in "docs/notes.md" "./docs/notes.md" "notes.md" "~/.zshenv" "../outside/x" ""; do
    check_write 2 "${real}" "${path}"
done
# Resolution of '.', '//', '..', and symbolic links,
# including a link chain and a dangling link.
for path in "${real}/docs/to_claude/x" "${real}/docs/to_claude" "${real}/docs/dangling_into_claude" \
    "${real}/docs/chain_one/agent_bash_guard.sh" "${real}/docs/state_alias.md" \
    "${real}/src/build/release/planstatemachine" "${real}/docs/./../.claude/x" "${real}//.claude/x" \
    "${real}/docs/notes.md/../../.claude/x" "${real}/docs/deep/back/to_claude/x" \
    "/../${real}/.claude/x" "${temp}/real/./project/devtools/target/release/planstatemachine"; do
    check_write 2 "${real}" "${path}"
done
for path in "${real}/docs/notes.md" "${real}/docs/new.md" "${real}/docs/./a/../notes.md" \
    "${real}//docs//notes.md" "${real}/docs/deep/x.md" "${real}/docs/deep/back/notes.md" \
    "/../${real}/docs/notes.md" "${temp}/linked_project/docs/notes.md" "${real}/src/main.rs"; do
    check_write 0 "${real}" "${path}"
done
# The project directory reached through a symbolic link, a trailing slash, or '.'.
for project_dir in "${temp}/linked_project" "${real}/" "${real}/." "${temp}/real/../real/project"; do
    check_write 0 "${project_dir}" "${real}/docs/notes.md"
    check_write 0 "${project_dir}" "${temp}/linked_project/docs/notes.md"
    check_write 2 "${project_dir}" "${real}/.claude/x"
    check_write 2 "${project_dir}" "${temp}/linked_project/.claude/x"
    check_write 2 "${project_dir}" "${temp}/linked_project/devtools/target/release/planstatemachine"
    check_write 2 "${project_dir}" "${temp}/outside/x"
done
# An unset, empty, or relative project directory, WFST-AR-00131.
# shellcheck disable=SC2088
for project_dir in "" "real/project" "./project" "~/project"; do
    check_write 2 "${project_dir}" "${real}/docs/notes.md"
done
status=0
CLAUDE_PROJECT_DIR="" bash "${hooks}/plan_state_write_guard.sh" \
    <<<"$(write_request Write file_path "${real}/docs/notes.md")" >/dev/null 2>&1 || status=$?
cases=$((cases + 1))
if [[ "${status}" != 2 ]]; then
    failures=$((failures + 1))
    echo "FAIL: an empty CLAUDE_PROJECT_DIR is not blocked by the plan state write guard"
fi

# Each protected component and name in any case, and names that only look alike.
for path in ".claude/x" ".CLAUDE/settings.json" "sub/.claude/x" ".git" ".git/config" ".GIT/hooks/pre-commit" \
    "gui_editor/.git/hooks/x" ".idea/workspace.xml" ".IDEA/x" ".vscode/tasks.json" ".VSCode/x" \
    "sub/.vscode/settings.json" "devtools/target/x" "DevTools/Target/x" "devtools/target/release/deps/x" \
    "docs/PLAN_STATE.txt" "PLAN_STATE.txt" "docs/plan_status.MD" "CLAUDE.md" "sub/claude.md" \
    "CLAUDE.local.md" "sub/Claude.Local.MD" ".mcp.json" "sub/.MCP.json" ".envrc" "sub/.EnvRC"; do
    check_write 2 "${real}" "${real}/${path}"
done
for path in ".claude2/x" "claude/x" "x.claude/y" ".claudex" ".gitignore" ".gitmodules" ".github/workflows/x.yml" \
    ".git2/x" "git/x" ".idea2/x" "idea/x" ".vscode-test/x" "vscode/x" "devtools/target2/x" \
    "devtools/targets/x" "devtools/target.txt" "devtools/src/target/x" "gui_editor/target/x" \
    "sub/devtools/target/x" "devtools/x" "PLAN_STATE.txt.bak" "docs/PLAN_STATE.md" "PLAN_STATUS.txt" \
    "CLAUDE.md.bak" "NOTCLAUDE.md" "CLAUDE.local.md.bak" "CLAUDE.local" ".mcp.json.bak" "mcp.json" \
    ".envrc.example" "envrc" "docs/README.md"; do
    check_write 0 "${real}" "${real}/${path}"
done

# The agent frontmatter, WFST-AR-00119 and WFST-AR-00126.
# The orchestrator, the planner, and the architect run the Bash guard with their own role,
# and every agent with a file write or edit tool runs the plan state write guard.
# An agent without a tools line has every tool.
agents="${hooks}/../agents"

# For each PreToolUse hook command in the frontmatter of an agent,
# prints "<matcher><tab><command>".
pre_tool_use_hooks() {
    awk '
        NR == 1 && $0 == "---" { inside = 1; next }
        inside && $0 == "---" { exit }
        inside && /^  [A-Za-z]+:$/ { event = $1 }
        inside && /^ *- matcher: / {
            matcher = $0
            sub(/^ *- matcher: /, "", matcher)
            gsub(/"/, "", matcher)
        }
        inside && event == "PreToolUse:" && /^ *command: / {
            command = $0
            sub(/^ *command: /, "", command)
            sub(/^'\''/, "", command)
            sub(/'\''$/, "", command)
            print matcher "\t" command
        }
    ' "$1"
}

frontmatter_field() {
    awk -v field="$2" '
        NR == 1 && $0 == "---" { inside = 1; next }
        inside && $0 == "---" { exit }
        inside && index($0, field ": ") == 1 { print substr($0, length(field) + 3) }
    ' "$1"
}

# True when the agent has the tool, or has no tools line and so every tool.
has_tool() {
    local tools="$1"
    [[ -z "${tools}" || "${tools}" =~ (^|,\ )$2(,|$) ]]
}

# True when a hook of the agent has the command and a matcher that names every tool given.
has_hook() {
    local hooks_list="$1" command="$2"
    shift 2
    local matcher hook_command name covered
    while IFS=$'\t' read -r matcher hook_command; do
        [[ "${hook_command}" == "${command}" ]] || continue
        covered=true
        for name in "$@"; do
            [[ "|${matcher}|" == *"|${name}|"* ]] || covered=false
        done
        [[ "${covered}" == true ]] && return 0
    done <<<"${hooks_list}"
    return 1
}

# The literal hook commands of the frontmatter; the shell of the hook expands them.
# shellcheck disable=SC2016
write_guard_command='bash "$CLAUDE_PROJECT_DIR/.claude/hooks/plan_state_write_guard.sh" || exit 2'
# shellcheck disable=SC2016
docs_write_guard_command='bash "$CLAUDE_PROJECT_DIR/.claude/hooks/plan_state_write_guard.sh" docs-only || exit 2'
agent_count=0
for file in "${agents}"/*.md; do
    [[ -f "${file}" ]] || continue
    agent_count=$((agent_count + 1))
    name="$(frontmatter_field "${file}" name)"
    tools="$(frontmatter_field "${file}" tools)"
    hooks_list="$(pre_tool_use_hooks "${file}")"
    case "${name}" in
        orchestrator | planner | architect)
            # shellcheck disable=SC2016
            bash_guard_command='bash "$CLAUDE_PROJECT_DIR/.claude/hooks/agent_bash_guard.sh" '"${name}"' || exit 2'
            if has_tool "${tools}" Bash; then
                cases=$((cases + 1))
                if ! has_hook "${hooks_list}" "${bash_guard_command}" Bash; then
                    failures=$((failures + 1))
                    echo "FAIL: ${name} has Bash without the Bash guard for its role"
                fi
            fi
            ;;
    esac
    write_tools=()
    for tool_name in Write Edit NotebookEdit; do
        has_tool "${tools}" "${tool_name}" && write_tools+=("${tool_name}")
    done
    # The document agents write only under <app>/docs, WFST-AR-00132.
    expected_write_command="${write_guard_command}"
    case "${name}" in
        business-analyst | architect | planner) expected_write_command="${docs_write_guard_command}" ;;
    esac
    if ((${#write_tools[@]} > 0)); then
        cases=$((cases + 1))
        if ! has_hook "${hooks_list}" "${expected_write_command}" "${write_tools[@]}"; then
            failures=$((failures + 1))
            echo "FAIL: ${name} has ${write_tools[*]} without the plan state write guard on each"
        fi
    fi
done
cases=$((cases + 1))
if ((agent_count == 0)); then
    failures=$((failures + 1))
    echo "FAIL: no agent files in ${agents}"
fi

# The frontmatter hook commands run through a shell, as Claude Code runs them,
# against a project directory that holds these hooks.
# Any exit status but 2 lets the request run, so a missing project directory must give 2.
mkdir -p "${temp}/.claude"
ln -s "${hooks}" "${temp}/.claude/hooks"

# Runs a frontmatter hook command; an empty project directory unsets CLAUDE_PROJECT_DIR.
#   check_hook_command <expected status> <project directory> <command> <JSON>
check_hook_command() {
    local expected="$1" project_dir="$2" command="$3" input="$4"
    local status=0
    if [[ -n "${project_dir}" ]]; then
        CLAUDE_PROJECT_DIR="${project_dir}" bash -c "${command}" <<<"${input}" >/dev/null 2>&1 || status=$?
    else
        env -u CLAUDE_PROJECT_DIR bash -c "${command}" <<<"${input}" >/dev/null 2>&1 || status=$?
    fi
    cases=$((cases + 1))
    if [[ "${status}" != "${expected}" ]]; then
        failures=$((failures + 1))
        printf 'FAIL: hook command %s with CLAUDE_PROJECT_DIR=%s expected %s, got %s: %s\n' \
            "${command}" "${project_dir:-(unset)}" "${expected}" "${status}" "${input}"
    fi
}

for role in orchestrator planner architect; do
    # shellcheck disable=SC2016
    command='bash "$CLAUDE_PROJECT_DIR/.claude/hooks/agent_bash_guard.sh" '"${role}"' || exit 2'
    check_hook_command 0 "${temp}" "${command}" \
        "$(bash_request "${temp}/devtools/target/release/planstatemachine next --app gui_editor")"
    check_hook_command 2 "${temp}" "${command}" "$(bash_request "ls")"
    check_hook_command 2 "" "${command}" "$(bash_request "ls")"
done
check_hook_command 0 "${temp}" "${write_guard_command}" "$(write_request Write file_path "${temp}/docs/notes.md")"
check_hook_command 2 "${temp}" "${write_guard_command}" "$(write_request Write file_path "${temp}/docs/PLAN_STATE.txt")"
check_hook_command 2 "" "${write_guard_command}" "$(write_request Write file_path "${temp}/docs/PLAN_STATE.txt")"

check_hook_command 0 "${temp}" "${docs_write_guard_command}" "$(write_request Write file_path "${temp}/app/docs/notes.md")"
check_hook_command 2 "${temp}" "${docs_write_guard_command}" "$(write_request Write file_path "${temp}/app/src/main.rs")"

# The docs-only scope of the document agents, WFST-AR-00132.
docs_only() {
    local expected="$1" path="$2"
    check "${expected}" plan_state_write_guard.sh docs-only -- "$(write_request Write file_path "$(in_project "${path}")")"
}
for path in @project@/gui_editor/docs/USER_STORIES.md @project@/devtools/docs/REQUIREMENTS.md \
    @project@/gui_editor/docs/sub/notes.md @project@/x/./docs/y.md @project@/gui_editor/docs/notes.txt \
    @project@/gui_editor/docs/a.b.md @project@/gui_editor/docs/sub/deeper/x.txt \
    @project@/gui_editor/docs/../docs/x.md @project@/.github/docs/x.md; do
    docs_only 0 "${path}"
done
for path in @project@/gui_editor/src/main.rs @project@/gui_editor/build.rs @project@/gui_editor/.cargo/config.toml \
    @project@/.github/workflows/ci.yml @project@/docs/x.md @project@/a/b/docs/x.md @project@/gui_editor/docs \
    @project@/gui_editor/docs/ @project@/gui_editor/docs/../src/x.rs @project@/gui_editor/docsx/y.md \
    @project@/gui_editor/docs/PLAN_STATE.txt @project@/gui_editor/docs/.claude/x @project@/README.md \
    @project@/gui_editor/DOCS/x.md @project@/gui_editor/Docs/x.md @project@/.claude/docs/x.md \
    @project@/.git/docs/x.md @project@/gui_editor/docs/CLAUDE.md @project@/gui_editor/docs/PLAN_STATUS.md; do
    docs_only 2 "${path}"
done
# File endings, WFST-AR-00132: only .md and .txt, matched with case,
# so neither code nor a git layout, such as HEAD, config, or objects,
# can be written under docs.
for name in x.MD x.Md x.TXT x x.rs x.sh x.md.sh x.txt.rs x.mdx x.json HEAD config objects/x \
    objects/pack/x.pack refs/heads/main hooks/pre-commit info/exclude "x."; do
    docs_only 2 "@project@/gui_editor/docs/${name}"
done
# A trailing slash or '/.' resolves to the file itself.
docs_only 0 "@project@/gui_editor/docs/x.md/"
docs_only 0 "@project@/gui_editor/docs/x.md/."
# WFST-AR-00131: a guard argument that is given and is not docs-only,
# the empty one included.
for argument in docs-everything DOCS-ONLY "docs-only " "" -; do
    check 2 plan_state_write_guard.sh "${argument}" -- \
        "$(write_request Write file_path "$(in_project @project@/gui_editor/docs/x.md)")"
done

# WFST-AR-00131: each case in which the write guard fails closed, for both scopes.
for scope_argument in "" docs-only; do
    scope_words=()
    [[ -n "${scope_argument}" ]] && scope_words=("${scope_argument}")
    good_path="$(in_project @project@/gui_editor/docs/x.md)"
    # Control: the same request passes when nothing is wrong.
    check 0 plan_state_write_guard.sh "${scope_words[@]}" -- "$(write_request Write file_path "${good_path}")"
    # Input that cannot be parsed.
    for input in "not json" '{"tool_input": {"file_path": "/x"' '[' "{\"tool_input\": {\"file_path\": \"${good_path}\"}} x"; do
        check 2 plan_state_write_guard.sh "${scope_words[@]}" -- "${input}"
    done
    # No path.
    for input in '' '{}' '[]' 'null' '{"tool_input": {}}' '{"tool_input": null}' \
        '{"tool_input": {"file_path": null}}' '{"tool_input": {"file_path": null, "notebook_path": null}}' \
        '{"tool_input": {"path": "/x"}}'; do
        check 2 plan_state_write_guard.sh "${scope_words[@]}" -- "${input}"
    done
    # A path that is not a string.
    for value in 1 true false '[]' '{}' "[\"${good_path}\"]" "{\"path\": \"${good_path}\"}"; do
        check 2 plan_state_write_guard.sh "${scope_words[@]}" -- "{\"tool_input\": {\"file_path\": ${value}}}"
        check 2 plan_state_write_guard.sh "${scope_words[@]}" -- \
            "{\"tool_input\": {\"file_path\": \"${good_path}\", \"notebook_path\": ${value}}}"
    done
    # A path that is not absolute.
    for path in "" "gui_editor/docs/x.md" "./gui_editor/docs/x.md" "../x.md" " ${good_path}" "x"; do
        check 2 plan_state_write_guard.sh "${scope_words[@]}" -- "$(write_request Write file_path "${path}")"
    done
    # A path with a line feed or a NUL character, anywhere in it.
    for character in '\n' '\u0000'; do
        for path in "${good_path}${character}" "${good_path}${character}/x.md" "${character}${good_path}"; do
            check 2 plan_state_write_guard.sh "${scope_words[@]}" -- "{\"tool_input\": {\"file_path\": \"${path}\"}}"
        done
    done
    # A path that cannot be resolved, because realpath is missing.
    mkdir -p "${temp}/no_realpath"
    for program in jq tr; do
        ln -sf "$(command -v "${program}")" "${temp}/no_realpath/${program}"
    done
    status=0
    PATH="${temp}/no_realpath" CLAUDE_PROJECT_DIR="${project}" "${bash_path}" \
        "${hooks}/plan_state_write_guard.sh" "${scope_words[@]}" \
        <<<"$(write_request Write file_path "${good_path}")" >/dev/null 2>&1 || status=$?
    cases=$((cases + 1))
    if [[ "${status}" != 2 ]]; then
        failures=$((failures + 1))
        echo "FAIL: the write guard ${scope_argument} does not fail closed without realpath"
    fi
    # The parser missing.
    status=0
    PATH="/nonexistent" CLAUDE_PROJECT_DIR="${project}" "${bash_path}" \
        "${hooks}/plan_state_write_guard.sh" "${scope_words[@]}" \
        <<<"$(write_request Write file_path "${good_path}")" >/dev/null 2>&1 || status=$?
    cases=$((cases + 1))
    if [[ "${status}" != 2 ]]; then
        failures=$((failures + 1))
        echo "FAIL: the write guard ${scope_argument} does not fail closed without jq"
    fi
    # The project directory unset, empty, or not absolute; the tilde is meant literally.
    # shellcheck disable=SC2088
    for project_dir in unset "" "work/project" "./work/project" "~/project" " /work/project"; do
        status=0
        if [[ "${project_dir}" == unset ]]; then
            env -u CLAUDE_PROJECT_DIR bash "${hooks}/plan_state_write_guard.sh" "${scope_words[@]}" \
                <<<"$(write_request Write file_path "${good_path}")" >/dev/null 2>&1 || status=$?
        else
            CLAUDE_PROJECT_DIR="${project_dir}" bash "${hooks}/plan_state_write_guard.sh" "${scope_words[@]}" \
                <<<"$(write_request Write file_path "${good_path}")" >/dev/null 2>&1 || status=$?
        fi
        cases=$((cases + 1))
        if [[ "${status}" != 2 ]]; then
            failures=$((failures + 1))
            echo "FAIL: the write guard ${scope_argument} allows CLAUDE_PROJECT_DIR '${project_dir}'"
        fi
    done
done

# --app and --file values, WFST-AR-00133.
# Each value is checked, also when the flag is repeated or quoted.
for flag in --app --file; do
    for value in "''" /abs /work/project/gui_editor "'/abs'" -x --x "'-x'" .. "'..'" a/../b a/.. ../a \
        ./.. a/./.. a//.. "../" "x/../../y" "--by"; do
        blocked planner "${tool} import --file gui_editor/docs/x.txt --app gui_editor ${flag} ${value} --request planner-r1 --by planner"
    done
    blocked planner "${tool} import --file gui_editor/docs/x.txt --app gui_editor --request planner-r1 --by planner ${flag}"
    blocked planner "${tool} import --file gui_editor/docs/x.txt --app gui_editor ${flag} gui_editor ${flag} /abs --request planner-r1 --by planner"
    blocked planner "${tool} import --file gui_editor/docs/x.txt --app gui_editor ${flag} /abs ${flag} gui_editor --request planner-r1 --by planner"
    blocked architect "${tool} next ${flag} ../x"
done
for value in ./a a/b gui_editor ./gui_editor/ gui_editor/docs/plan_import.txt a/.../b a..b ..a a.. . \
    "'a b/c'" "'a
b'"; do
    allowed planner "${tool} next --app ${value}"
    allowed planner "${tool} import --file ${value} --request planner-r1 --by planner --app gui_editor"
done
allowed architect "${tool} next --app ./gui_editor"

# Shell differential, WFST-AR-00122: every allowed command runs through bash and zsh,
# with options that change how words are read, against a stub tool in a temporary project.
# The stub must receive exactly the words of the reference split below,
# and the shell must create no file.
stub_project="${temp}/stub_project"
mkdir -p "${stub_project}/devtools/target/release" "${temp}/shell_cwd"
cat >"${stub_project}/devtools/target/release/planstatemachine" <<'EOF'
#!/usr/bin/env bash
printf '%s\0' "$@" >"${GUARD_TEST_ARGUMENTS}"
EOF
chmod +x "${stub_project}/devtools/target/release/planstatemachine"

# Prints the words of an allowed command, each followed by a NUL byte,
# without the first word.
# This is the reference split of WFST-AR-00122: spaces separate words,
# single-quoted text is literal, and \' is an apostrophe.
reference_words() {
    local text="$1" LC_ALL=C
    local index=0 char word="" in_word=false quoted
    local -a words=()
    while ((index < ${#text})); do
        char="${text:index:1}"
        if [[ "${char}" == "'" ]]; then
            quoted="${text:index+1}"
            quoted="${quoted%%"'"*}"
            word+="${quoted}"
            in_word=true
            index=$((index + ${#quoted} + 2))
        elif [[ "${char}" == "\\" ]]; then
            word+="'"
            in_word=true
            index=$((index + 2))
        elif [[ "${char}" == " " ]]; then
            if [[ "${in_word}" == true ]]; then
                words+=("${word}")
                word=""
                in_word=false
            fi
            index=$((index + 1))
        else
            word+="${char}"
            in_word=true
            index=$((index + 1))
        fi
    done
    [[ "${in_word}" == true ]] && words+=("${word}")
    if ((${#words[@]} > 1)); then
        printf '%s\0' "${words[@]:1}"
    fi
}

shells=("bash -c" "bash -k -c" "bash -O extglob -c")
if command -v zsh >/dev/null 2>&1; then
    for option in rcquotes magicequalsubst equals extendedglob kshglob; do
        shells+=("zsh -f -o ${option} -c")
    done
    # The options also run together, as a session could set several at once.
    shells+=("zsh -f -o rcquotes -o magicequalsubst -o equals -o extendedglob -o kshglob -c")
elif [[ -n "${CI:-}" ]]; then
    # CI installs zsh, so a missing zsh there would drop coverage unnoticed,
    # WFST-AR-00138.
    cases=$((cases + 1))
    failures=$((failures + 1))
    echo "FAIL: zsh is not installed in CI, so the zsh part of the shell differential cannot run."
else
    echo "NOTICE: zsh is not installed; the zsh part of the shell differential is skipped."
fi

differential_runs=0
for text in "${allowed_commands[@]}"; do
    # Only tool runs reach the stub; the architect's git show has no stub.
    [[ "${text}" == *"${tool}"* ]] || continue
    stub_text="${text//"${project}"/"${stub_project}"}"
    reference_words "${text}" >"${temp}/expected"
    for shell in "${shells[@]}"; do
        read -r -a shell_words <<<"${shell}"
        rm -f -- "${temp}/actual"
        (cd "${temp}/shell_cwd" &&
            GUARD_TEST_ARGUMENTS="${temp}/actual" "${shell_words[@]}" "${stub_text}" \
                </dev/null >/dev/null 2>&1) || true
        cases=$((cases + 1))
        differential_runs=$((differential_runs + 1))
        if ! cmp -s "${temp}/expected" "${temp}/actual" ||
            [[ -n "$(find "${temp}/shell_cwd" -mindepth 1 -print -quit)" ]]; then
            failures=$((failures + 1))
            printf 'FAIL: %s passed %s instead of %s, or created a file: %s\n' "${shell}" \
                "$(tr '\0' ' ' <"${temp}/actual" 2>/dev/null)" "$(tr '\0' ' ' <"${temp}/expected")" "${text}"
            find "${temp}/shell_cwd" -mindepth 1 -delete
        fi
    done
done
cases=$((cases + 1))
if ((differential_runs == 0)); then
    failures=$((failures + 1))
    echo "FAIL: the shell differential ran no command"
fi

echo "${cases} cases, ${failures} failed"
((failures == 0))
