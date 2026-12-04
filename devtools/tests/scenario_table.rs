//! Scenario table check of the state machine draft.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`: WFST-AR-00144.
//! Story: WFST-STORY-00007-Criterion-1 and WFST-STORY-00007-Criterion-4.
//! Design: DD-020 in `devtools/docs/DESIGN.md`.
//!
//! The check reads the scenario table of `devtools/docs/proposed_statemachine_draft.md`
//! and the integration test sources in `devtools/tests`,
//! and reports each scenario that uses a tool command and that no test names.
//! A test names scenario `<id>` when its function name holds the word `scenario_<id>_`,
//! for example `scenario_i1_session_ends_with_task_in_progress`.
//! Each test name starts with the requirement ID it verifies.
//! The check only reads files; the other tests use synthetic data in memory.

use std::fs;
use std::path::{Path, PathBuf};

const DRAFT: &str = "docs/proposed_statemachine_draft.md";
const ID_COLUMN: &str = "ID";
const TOOL_COMMANDS_COLUMN: &str = "Tool commands";
/// The Tool commands cell of a scenario without a tool command starts with this word.
const NO_TOOL_COMMAND: &str = "none";

#[derive(Debug, PartialEq)]
struct Scenario {
    id: String,
    tool_commands: String,
}

impl Scenario {
    /// Fails closed: any cell that does not start with `none` counts as a tool command,
    /// so a new scenario with a misspelled or unquoted command still needs a test.
    fn uses_tool_command(&self) -> bool {
        !self.tool_commands.starts_with(NO_TOOL_COMMAND)
    }
}

fn cells(row: &str) -> Vec<String> {
    let inner = row.trim().trim_start_matches('|').trim_end_matches('|');
    inner
        .split('|')
        .map(|cell| cell.trim().to_owned())
        .collect()
}

fn is_separator(row: &str) -> bool {
    cells(row)
        .iter()
        .all(|cell| !cell.is_empty() && cell.chars().all(|c| c == '-' || c == ':'))
}

/// Reads the scenario table: the first table whose header holds the columns
/// `ID` and `Tool commands`.
/// Returns an error for a missing table, a missing separator row, a row with another
/// cell count than the header, an empty or repeated ID, or a table without rows.
fn scenario_table(draft: &str) -> Result<Vec<Scenario>, String> {
    let mut lines = draft.lines();
    let header = loop {
        let Some(line) = lines.next() else {
            return Err(format!(
                "no table with the columns `{ID_COLUMN}` and `{TOOL_COMMANDS_COLUMN}`"
            ));
        };
        if line.trim_start().starts_with('|') {
            let header = cells(line);
            if header.iter().any(|cell| cell == ID_COLUMN)
                && header.iter().any(|cell| cell == TOOL_COMMANDS_COLUMN)
            {
                break header;
            }
        }
    };
    let id_index = header.iter().position(|cell| cell == ID_COLUMN).unwrap();
    let commands_index = header
        .iter()
        .position(|cell| cell == TOOL_COMMANDS_COLUMN)
        .unwrap();
    if !lines.next().is_some_and(is_separator) {
        return Err("the scenario table has no separator row after its header".to_owned());
    }
    let mut scenarios: Vec<Scenario> = Vec::new();
    for row in lines.take_while(|line| line.trim_start().starts_with('|')) {
        let row_cells = cells(row);
        if row_cells.len() != header.len() {
            return Err(format!(
                "the scenario table row has {} cells, the header {}: {row}",
                row_cells.len(),
                header.len()
            ));
        }
        let id = row_cells[id_index].clone();
        if id.is_empty() {
            return Err(format!("the scenario table row has no ID: {row}"));
        }
        if scenarios.iter().any(|scenario| scenario.id == id) {
            return Err(format!("the scenario table repeats the ID {id}"));
        }
        scenarios.push(Scenario {
            id,
            tool_commands: row_cells[commands_index].clone(),
        });
    }
    if scenarios.is_empty() {
        return Err("the scenario table has no rows".to_owned());
    }
    Ok(scenarios)
}

/// Names of the test functions in one source: each `fn` directly below its attributes,
/// with `#[test]` among them and no `#[ignore`, because an ignored test proves nothing.
fn test_names(source: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut attributes: Vec<&str> = Vec::new();
    for line in source.lines().map(str::trim) {
        if line.starts_with("#[") {
            attributes.push(line);
            continue;
        }
        if let Some(signature) = line.strip_prefix("fn ")
            && attributes.contains(&"#[test]")
            && !attributes
                .iter()
                .any(|attribute| attribute.starts_with("#[ignore"))
        {
            let name: String = signature
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            names.push(name);
        }
        attributes.clear();
    }
    names
}

/// The word boundary on both sides keeps `scenario_z1_` apart from `scenario_z10_`.
fn names_scenario(test_name: &str, id: &str) -> bool {
    let word = format!("scenario_{id}_");
    test_name.starts_with(&word) || test_name.contains(&format!("_{word}"))
}

/// One gap line per scenario that uses a tool command and that no test names,
/// WFST-STORY-00007-Criterion-4.
fn scenario_gaps(scenarios: &[Scenario], test_names: &[String]) -> Vec<String> {
    scenarios
        .iter()
        .filter(|scenario| scenario.uses_tool_command())
        .filter(|scenario| {
            !test_names
                .iter()
                .any(|name| names_scenario(name, &scenario.id))
        })
        .map(|scenario| {
            format!(
                "scenario {} uses the tool commands {} and no test names it; \
                 add a test named `scenario_{}_...`",
                scenario.id, scenario.tool_commands, scenario.id
            )
        })
        .collect()
}

/// The integration test sources that Cargo runs: each `.rs` file directly in `tests`.
/// This file is left out, because its synthetic sources would name scenarios.
fn integration_test_sources(tests_dir: &Path) -> Vec<(PathBuf, String)> {
    let own_file = Path::new(file!()).file_name().unwrap();
    let mut sources = Vec::new();
    for entry in fs::read_dir(tests_dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file()
            && path.extension().is_some_and(|extension| extension == "rs")
            && path.file_name() != Some(own_file)
        {
            let text = fs::read_to_string(&path).unwrap();
            sources.push((path, text));
        }
    }
    sources
}

fn synthetic_table(rows: &[&str]) -> String {
    let mut table = String::from(
        "## Scenarios\n\n\
         | ID | Scenario | Expected path | Tool commands | Status |\n\
         | --- | --- | --- | --- | --- |\n",
    );
    for row in rows {
        table.push_str(row);
        table.push('\n');
    }
    table.push_str("\n## Open items\n");
    table
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn wfst_ar_00144_every_scenario_with_a_tool_command_has_a_named_test() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let draft = fs::read_to_string(crate_dir.join(DRAFT)).unwrap();
    let scenarios = scenario_table(&draft).unwrap_or_else(|error| panic!("{DRAFT}: {error}"));
    let sources = integration_test_sources(&crate_dir.join("tests"));
    assert!(
        sources
            .iter()
            .any(|(path, _)| path.ends_with("scenarios.rs")),
        "tests/scenarios.rs not found"
    );
    let test_names: Vec<String> = sources
        .iter()
        .flat_map(|(_, source)| test_names(source))
        .collect();
    let gaps = scenario_gaps(&scenarios, &test_names);
    assert!(
        gaps.is_empty(),
        "{DRAFT} holds scenarios without a test:\n{}",
        gaps.join("\n")
    );
}

#[test]
fn wfst_ar_00144_scenario_with_a_tool_command_and_no_named_test_is_a_gap() {
    let draft = synthetic_table(&[
        "| a | Tested | Path | `next` | Passed |",
        "| b | Added without a test | Path | `task state`, `next` | Open |",
    ]);
    let scenarios = scenario_table(&draft).unwrap();
    let gaps = scenario_gaps(&scenarios, &names(&["scenario_a_tested"]));
    assert_eq!(
        gaps,
        vec![
            "scenario b uses the tool commands `task state`, `next` and no test names it; \
             add a test named `scenario_b_...`"
        ]
    );
}

#[test]
fn wfst_ar_00144_scenario_without_a_tool_command_needs_no_test() {
    let draft = synthetic_table(&["| u | Agent only | Path | none (agent integration) | Passed |"]);
    let scenarios = scenario_table(&draft).unwrap();
    assert!(scenario_gaps(&scenarios, &[]).is_empty());
}

#[test]
fn wfst_ar_00144_tool_commands_cell_other_than_none_counts_as_a_tool_command() {
    let draft = synthetic_table(&[
        "| a | Unquoted command | Path | task state | Open |",
        "| b | Empty cell | Path |  | Open |",
    ]);
    let scenarios = scenario_table(&draft).unwrap();
    assert_eq!(scenario_gaps(&scenarios, &[]).len(), 2);
}

#[test]
fn wfst_ar_00144_scenario_id_matches_only_the_whole_word() {
    let draft = synthetic_table(&[
        "| z1 | Short ID | Path | `next` | Passed |",
        "| z10 | Long ID | Path | `next` | Passed |",
    ]);
    let scenarios = scenario_table(&draft).unwrap();
    let gaps = scenario_gaps(&scenarios, &names(&["scenario_z10_long_id"]));
    assert_eq!(gaps.len(), 1);
    assert!(gaps[0].starts_with("scenario z1 "), "{gaps:?}");
    let named_inside = names(&["wfst_ar_00081_scenario_z1_short_id", "scenario_z10_long_id"]);
    assert!(scenario_gaps(&scenarios, &named_inside).is_empty());
}

#[test]
fn wfst_ar_00144_only_running_test_functions_name_a_scenario() {
    let source = "\
        // fn scenario_a_in_a_comment() {}\n\
        fn scenario_b_helper() {}\n\
        #[test]\n\
        #[ignore = \"Defect-1\"]\n\
        fn scenario_c_ignored() {}\n\
        #[test]\n\
        fn scenario_d_runs() {}\n";
    assert_eq!(test_names(source), names(&["scenario_d_runs"]));
}

#[test]
fn wfst_ar_00144_unreadable_scenario_table_fails() {
    assert!(scenario_table("## Scenarios\n\nNo table.\n").is_err());
    let without_separator = "| ID | Scenario | Expected path | Tool commands | Status |\n\
                             | a | Path | Path | `next` | Passed |\n";
    assert!(scenario_table(without_separator).is_err());
    assert!(scenario_table(&synthetic_table(&[])).is_err());
    let short_row = synthetic_table(&["| a | Path | `next` | Passed |"]);
    assert!(scenario_table(&short_row).is_err());
    let repeated = synthetic_table(&[
        "| a | One | Path | `next` | Passed |",
        "| a | Two | Path | `next` | Passed |",
    ]);
    assert!(scenario_table(&repeated).is_err());
}
