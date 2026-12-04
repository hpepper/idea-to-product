//! Tester-written command line tests of the requirement status rule, independent of the
//! library tests in `requirement_status.rs`.
//!
//! Requirements, in `devtools/docs/REQUIREMENTS.md`:
//! WFST-FR-00204 and WFST-STORY-00001-Criterion-7 (superseded and retired are final).
//! Each case runs `req status` through the command line entry point, so the refusal status,
//! the exit status, and the unchanged state file are all checked together.

mod cli_support;

use cli_support::App;
use devtools::cli::Outcome;
use devtools::model::RequirementStatus;

/// Every status a requirement can hold before a change; `None` means no status yet.
const FROM: [Option<&str>; 5] = [
    None,
    Some("draft"),
    Some("approved"),
    Some("superseded"),
    Some("retired"),
];
const TO: [&str; 4] = ["draft", "approved", "superseded", "retired"];

/// The six changes WFST-FR-00204 lists, written out from the requirement text.
const ALLOWED: [(Option<&str>, &str); 6] = [
    (None, "draft"),
    (Some("draft"), "approved"),
    (Some("draft"), "retired"),
    (Some("approved"), "draft"),
    (Some("approved"), "superseded"),
    (Some("approved"), "retired"),
];

struct Requests<'a> {
    app: &'a App,
    next: u32,
}

impl Requests<'_> {
    fn id(&mut self) -> String {
        self.next += 1;
        format!("Tester-{}", self.next)
    }

    fn set(&mut self, req: &str, status: &str) -> Outcome {
        let request = self.id();
        let mut args = vec![
            "req",
            "status",
            "--id",
            req,
            "--status",
            status,
            "--request",
            &request,
        ];
        if status == "superseded" {
            args.extend(["--replaced-by", "Req-new"]);
        }
        self.app.run(&args)
    }

    fn set_ok(&mut self, req: &str, status: &str) {
        let outcome = self.set(req, status);
        assert_eq!(outcome.exit, 0, "{req} to {status}: {}", outcome.stderr);
    }
}

/// Brings Req-1 to `from` through allowed changes only, with an approved Req-new
/// as the replacement a supersession names.
fn app_with_req_1(test: &str, from: Option<&str>) -> App {
    let app = App::new(test);
    let mut requests = Requests { app: &app, next: 0 };
    requests.set_ok("Req-new", "draft");
    requests.set_ok("Req-new", "approved");
    let path: &[&str] = match from {
        None => &[],
        Some("draft") => &["draft"],
        Some("approved") => &["draft", "approved"],
        Some("superseded") => &["draft", "approved", "superseded"],
        Some("retired") => &["draft", "retired"],
        Some(other) => panic!("unknown status {other}"),
    };
    for status in path {
        requests.set_ok("Req-1", status);
    }
    app
}

fn change_args(to: &str, request: &str) -> Vec<String> {
    let mut args: Vec<String> = [
        "req",
        "status",
        "--id",
        "Req-1",
        "--status",
        to,
        "--request",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    args.push(request.to_owned());
    if to == "superseded" {
        args.extend(["--replaced-by".to_owned(), "Req-new".to_owned()]);
    }
    args
}

fn stored_status(app: &App, req: &str) -> Option<RequirementStatus> {
    app.plan()
        .requirement(&req.parse().unwrap())
        .map(|requirement| requirement.status)
}

/// WFST-FR-00204: each of the 20 combinations of a current status and a requested status,
/// through the command line.
/// The six listed changes are accepted and stored; every other change is refused with
/// `409 Conflict`, exit status 4, a reason naming both statuses, and an unchanged state file.
#[test]
fn wfst_fr_00204_tester_full_transition_matrix_through_command_line() {
    let mut accepted = 0;
    let mut refused = 0;
    for (index, from) in FROM.into_iter().enumerate() {
        for to in TO {
            let app = app_with_req_1(&format!("fr204-matrix-{index}-{to}"), from);
            let args = change_args(to, "Probe-1");
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            if ALLOWED.contains(&(from, to)) {
                app.ok(&args);
                assert_eq!(
                    stored_status(&app, "Req-1").map(RequirementStatus::name),
                    Some(to),
                    "{from:?} to {to}"
                );
                app.assert_report_current();
                accepted += 1;
            } else {
                let outcome = app.refused(&args, 409);
                let first = outcome.stderr.lines().next().unwrap();
                let from_name = from.unwrap_or("no status");
                assert_eq!(
                    first,
                    format!(
                        "409 Conflict: requirement Req-1 cannot change from {from_name} to {to}"
                    ),
                    "{from:?} to {to}"
                );
                refused += 1;
            }
        }
    }
    assert_eq!((accepted, refused), (6, 14));
}

/// WFST-FR-00204 and WFST-STORY-00001-Criterion-7: superseded and retired stay final after
/// the state file is read back, and after a chain of other accepted commands.
#[test]
fn wfst_fr_00204_tester_final_statuses_hold_across_reads_of_the_state_file() {
    for final_status in ["superseded", "retired"] {
        let app = app_with_req_1(&format!("fr204-final-{final_status}"), Some(final_status));
        let mut requests = Requests {
            app: &app,
            next: 100,
        };
        requests.set_ok("Req-2", "draft");
        requests.set_ok("Req-2", "approved");
        for to in TO {
            let args = change_args(to, &format!("Probe-{final_status}-{to}"));
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            app.refused(&args, 409);
        }
        assert_eq!(
            stored_status(&app, "Req-1").map(RequirementStatus::name),
            Some(final_status)
        );
    }
}

/// WFST-FR-00204: a status loaded from a state file is the status the rule checks against,
/// so a retired requirement written to the file is final in a new process too.
#[test]
fn wfst_fr_00204_tester_rule_uses_status_from_state_file_after_restart() {
    let app = app_with_req_1("fr204-restart", Some("retired"));
    let saved = app.state_text();
    assert!(saved.contains("id=Req-1\tstatus=retired"), "{saved}");
    let fresh = App::new("fr204-restart-copy");
    std::fs::write(fresh.state(), &saved).unwrap();
    fresh.refused(
        &[
            "req",
            "status",
            "--id",
            "Req-1",
            "--status",
            "draft",
            "--request",
            "Probe-9",
        ],
        409,
    );
}

/// WFST-FR-00204: draft to draft and approved to approved are refused even when the
/// request ID is new, so a repeated status is not a silent no-op that writes a revision.
/// A repeat of the same request ID still returns the first answer, WFST-AR-00089.
#[test]
fn wfst_fr_00204_tester_same_status_with_new_request_is_refused_repeat_request_is_replayed() {
    let app = App::new("fr204-same-status");
    let first = app.ok(&[
        "req",
        "status",
        "--id",
        "Req-1",
        "--status",
        "draft",
        "--request",
        "R-1",
    ]);
    let replay = app.ok(&[
        "req",
        "status",
        "--id",
        "Req-1",
        "--status",
        "draft",
        "--request",
        "R-1",
    ]);
    assert_eq!(first, replay);
    app.refused(
        &[
            "req",
            "status",
            "--id",
            "Req-1",
            "--status",
            "draft",
            "--request",
            "R-2",
        ],
        409,
    );
    app.ok(&[
        "req",
        "status",
        "--id",
        "Req-1",
        "--status",
        "approved",
        "--request",
        "R-3",
    ]);
    app.refused(
        &[
            "req",
            "status",
            "--id",
            "Req-1",
            "--status",
            "approved",
            "--request",
            "R-4",
        ],
        409,
    );
}

/// WFST-FR-00204: a supersession refused by the rule is refused even with a valid,
/// approved replacement, and a requirement with no status cannot be created as superseded.
#[test]
fn wfst_fr_00204_tester_supersession_from_draft_or_no_status_refused_with_valid_replacement() {
    for (index, from) in [None, Some("draft")].into_iter().enumerate() {
        let app = app_with_req_1(&format!("fr204-supersede-{index}"), from);
        let outcome = app.refused(
            &[
                "req",
                "status",
                "--id",
                "Req-1",
                "--status",
                "superseded",
                "--replaced-by",
                "Req-new",
                "--request",
                "Probe-1",
            ],
            409,
        );
        assert!(
            outcome.stderr.contains("cannot change from"),
            "{}",
            outcome.stderr
        );
    }
}

/// WFST-STORY-00001-Criterion-7: a retired or superseded requirement ID is not reused as
/// the ID of a story or a task.
#[test]
fn wfst_story_00001_criterion_7_tester_final_requirement_id_not_reused_by_other_kind() {
    for final_status in ["superseded", "retired"] {
        let app = app_with_req_1(&format!("crit7-reuse-{final_status}"), Some(final_status));
        let story = app.run(&[
            "story",
            "add",
            "--id",
            "Req-1",
            "--increment",
            "Inc-1",
            "--request",
            "Probe-1",
        ]);
        assert_eq!(story.exit, 4, "story add reused Req-1: {}", story.stdout);
        assert_eq!(
            stored_status(&app, "Req-1").map(RequirementStatus::name),
            Some(final_status)
        );
    }
}

/// Security, WFST-FR-00204: malformed and injection-style status values and IDs are refused
/// without a change, and the refusal does not echo file system paths of the application.
#[test]
fn wfst_fr_00204_tester_malformed_and_injection_input_refused_without_change() {
    let app = app_with_req_1("fr204-malformed", Some("draft"));
    let app_path = app.app_arg();
    for status in [
        "Approved",
        "APPROVED",
        "",
        " approved",
        "approved\n",
        "approved;rm -rf /",
        "none",
    ] {
        let args = [
            "req",
            "status",
            "--id",
            "Req-1",
            "--status",
            status,
            "--request",
            "Probe-s",
        ];
        let state = app.state_text();
        let outcome = app.run(&args);
        assert_eq!(outcome.exit, 4, "{status:?} accepted: {}", outcome.stdout);
        assert_eq!(app.state_text(), state, "{status:?} changed the state");
        assert!(!outcome.stderr.contains(&app_path), "{}", outcome.stderr);
    }
    for req in [
        "../Req-1",
        "Req-1\nrequirement\tid=Req-9\tstatus=approved",
        "Req-1\tstatus=approved",
        "<script>",
        "plan",
        "Req-1'; --",
    ] {
        let args = [
            "req",
            "status",
            "--id",
            req,
            "--status",
            "draft",
            "--request",
            "Probe-i",
        ];
        let state = app.state_text();
        let outcome = app.run(&args);
        assert_eq!(outcome.exit, 4, "{req:?} accepted: {}", outcome.stdout);
        assert_eq!(app.state_text(), state, "{req:?} changed the state");
        assert!(!outcome.stderr.contains(&app_path), "{}", outcome.stderr);
    }
    assert_eq!(stored_status(&app, "Req-1"), Some(RequirementStatus::Draft));
}

/// Authorization: only orchestrator, planner, and architect change a requirement status;
/// a refused caller does not get past the status rule either way.
#[test]
fn wfst_fr_00204_tester_wrong_role_cannot_change_status() {
    let app = app_with_req_1("fr204-role", Some("draft"));
    for by in ["developer", "tester", "reviewer", "product-owner", ""] {
        let state = app.state_text();
        let outcome = app.run(&[
            "req",
            "status",
            "--id",
            "Req-1",
            "--status",
            "approved",
            "--request",
            "Probe-r",
            "--by",
            by,
        ]);
        assert_eq!(outcome.exit, 4, "--by {by:?} accepted");
        assert_eq!(app.state_text(), state);
    }
}
