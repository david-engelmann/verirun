//! DAG validation fault oracles (INV-DAG-1 to INV-DAG-11).
//!
//! Every test feeds a parsed run file to core validation and
//! asserts the exact first error, because the fixed check order of
//! section 7.1 makes the first error a pure function of the spec
//! bytes.

#![forbid(unsafe_code)]

use verirun_core::dag::{ValidatedDag, validate_run_spec};
use verirun_core::error::{DagError, PathErrorKind};
use verirun_core::parse::parse;
use verirun_core::value::Value;

fn spec(json: &str) -> Value {
    parse(json.as_bytes()).expect("test spec parses")
}

fn validate(json: &str) -> Result<ValidatedDag, DagError> {
    validate_run_spec(&spec(json))
}

fn task(id: &str) -> String {
    format!(
        r#"{{"task_id":"{id}","executable":"run","args":[],"env":{{}},"inputs":[],"outputs":[],"depends_on":[]}}"#
    )
}

fn task_with(id: &str, extra: &str) -> String {
    format!(
        r#"{{"task_id":"{id}","executable":"run","args":[],"env":{{}},"inputs":[],"outputs":[],"depends_on":[],{extra}}}"#
    )
}

fn run(tasks: &[String]) -> String {
    format!(r#"{{"tasks":[{}]}}"#, tasks.join(","))
}

#[test]
fn fault_cycle_table() {
    // A self dependency.
    let mut selfish = task("a");
    selfish = selfish.replace(r#""depends_on":[]}"#, r#""depends_on":["a"]}"#);
    assert_eq!(
        validate(&run(&[selfish])),
        Err(DagError::Cycle {
            remnants: vec!["a".to_string()]
        })
    );

    // A two cycle.
    let cyc_a = task("a").replace(r#""depends_on":[]}"#, r#""depends_on":["b"]}"#);
    let cyc_b = task("b").replace(r#""depends_on":[]}"#, r#""depends_on":["a"]}"#);
    assert_eq!(
        validate(&run(&[cyc_a, cyc_b])),
        Err(DagError::Cycle {
            remnants: vec!["a".to_string(), "b".to_string()]
        })
    );

    // A cycle inside a large acyclic graph: the remnants are
    // exactly the cyclic tasks, sorted, and nothing else.
    let mut tasks: Vec<String> = vec![task("t0")];
    for index in 1..8 {
        let chained = task(&format!("t{index}")).replace(
            r#""depends_on":[]}"#,
            &format!(r#""depends_on":["t{}"]}}"#, index - 1),
        );
        tasks.push(chained);
    }
    let cyc_x = task("x").replace(r#""depends_on":[]}"#, r#""depends_on":["z"]}"#);
    let cyc_y = task("y").replace(r#""depends_on":[]}"#, r#""depends_on":["x"]}"#);
    let cyc_z = task("z").replace(r#""depends_on":[]}"#, r#""depends_on":["y"]}"#);
    tasks.extend([cyc_x, cyc_y, cyc_z]);
    assert_eq!(
        validate(&run(&tasks)),
        Err(DagError::Cycle {
            remnants: vec!["x".to_string(), "y".to_string(), "z".to_string()]
        })
    );

    // A diamond is not a cycle and validates, with an order that
    // respects every edge.
    let top = task("top");
    let left = task("left").replace(r#""depends_on":[]}"#, r#""depends_on":["top"]}"#);
    let right = task("right").replace(r#""depends_on":[]}"#, r#""depends_on":["top"]}"#);
    let join = task("join").replace(r#""depends_on":[]}"#, r#""depends_on":["left","right"]}"#);
    let dag = validate(&run(&[top, left, right, join])).expect("diamond validates");
    let position = |id: &str| {
        dag.order
            .iter()
            .position(|t| t == id)
            .expect("task ordered")
    };
    assert!(position("top") < position("left"));
    assert!(position("top") < position("right"));
    assert!(position("left") < position("join"));
    assert!(position("right") < position("join"));
    assert_eq!(dag.order.len(), 4);
}

#[test]
fn fault_missing_dependency() {
    let a = task("a").replace(r#""depends_on":[]}"#, r#""depends_on":["ghost"]}"#);
    assert_eq!(
        validate(&run(&[a])),
        Err(DagError::UnknownDependency {
            task_id: "a".to_string(),
            missing: "ghost".to_string()
        })
    );

    // An id that differs only in case is a different id, and
    // missing.
    let b = task("b").replace(r#""depends_on":[]}"#, r#""depends_on":["Task"]}"#);
    let lower = task("task");
    assert_eq!(
        validate(&run(&[b, lower])),
        Err(DagError::UnknownDependency {
            task_id: "b".to_string(),
            missing: "Task".to_string()
        })
    );

    // An id that differs only in trailing whitespace is a
    // different id, and missing.
    let c = task("c").replace(r#""depends_on":[]}"#, r#""depends_on":["a "]}"#);
    let plain = task("a");
    assert_eq!(
        validate(&run(&[c, plain])),
        Err(DagError::UnknownDependency {
            task_id: "c".to_string(),
            missing: "a ".to_string()
        })
    );
}

#[test]
fn fault_duplicate_task_id() {
    // Duplication across non-adjacent positions in the file.
    let tasks = vec![task("a"), task("b"), task("c"), task("a")];
    assert_eq!(
        validate(&run(&tasks)),
        Err(DagError::DuplicateTaskId {
            task_id: "a".to_string()
        })
    );
}

#[test]
fn fault_colliding_outputs_incl_normalized() {
    // The same path claimed by two tasks.
    let a = task("a").replace(r#""outputs":[]"#, r#""outputs":["out.txt"]"#);
    let b = task("b").replace(r#""outputs":[]"#, r#""outputs":["out.txt"]"#);
    assert_eq!(
        validate(&run(&[a, b])),
        Err(DagError::CollidingOutput {
            path: "out.txt".to_string(),
            first_task: "a".to_string(),
            second_task: "b".to_string()
        })
    );

    // The same path claimed twice by one task.
    let solo = task("solo").replace(r#""outputs":[]"#, r#""outputs":["x.txt","x.txt"]"#);
    assert_eq!(
        validate(&run(&[solo])),
        Err(DagError::CollidingOutput {
            path: "x.txt".to_string(),
            first_task: "solo".to_string(),
            second_task: "solo".to_string()
        })
    );

    // A collision that only exists after normalization: the two
    // spellings are one path.
    let dotted = task("d").replace(r#""outputs":[]"#, r#""outputs":["a/./b.txt"]"#);
    let plain = task("p").replace(r#""outputs":[]"#, r#""outputs":["a/b.txt"]"#);
    assert_eq!(
        validate(&run(&[dotted, plain])),
        Err(DagError::CollidingOutput {
            path: "a/b.txt".to_string(),
            first_task: "d".to_string(),
            second_task: "p".to_string()
        })
    );

    // A leading dot component normalizes away as well.
    let dotted = task("d").replace(r#""outputs":[]"#, r#""outputs":["./x.txt"]"#);
    let plain = task("p").replace(r#""outputs":[]"#, r#""outputs":["x.txt"]"#);
    assert_eq!(
        validate(&run(&[dotted, plain])),
        Err(DagError::CollidingOutput {
            path: "x.txt".to_string(),
            first_task: "d".to_string(),
            second_task: "p".to_string()
        })
    );
}

// The SDK mirror's correction table carries one entry per
// character where a supported Python's Unicode table folds
// to identity while this fold resolves the case partner.
// The pins below run the entries through validation, so a
// toolchain move that shifts the fold fails them instead
// of silently desynchronising the mirror. The SDK suite
// pins the same entries from its side.
//
// The fold itself is measured at two toolchains, the
// pinned 1.100.0 and the 1.88 MSRV floor. Sixty-seven
// pairs collide under both. The other forty-eight rest on
// case mappings the older toolchain's tables do not carry,
// so they collide only at the pin. That set is pinned as
// all or nothing below, because a toolchain either carries
// those mappings or does not. A partial count is a fold no
// measured toolchain explains, and the tables then need
// regenerating.
const CORRECTION_PAIRS_EVERYWHERE: &[(char, char)] = &[
    ('\u{1c89}', '\u{1c8a}'),
    ('\u{2c2f}', '\u{2c5f}'),
    ('\u{a7c0}', '\u{a7c1}'),
    ('\u{a7cb}', '\u{264}'),
    ('\u{a7cc}', '\u{a7cd}'),
    ('\u{a7d0}', '\u{a7d1}'),
    ('\u{a7d6}', '\u{a7d7}'),
    ('\u{a7d8}', '\u{a7d9}'),
    ('\u{a7da}', '\u{a7db}'),
    ('\u{a7dc}', '\u{19b}'),
    ('\u{10570}', '\u{10597}'),
    ('\u{10571}', '\u{10598}'),
    ('\u{10572}', '\u{10599}'),
    ('\u{10573}', '\u{1059a}'),
    ('\u{10574}', '\u{1059b}'),
    ('\u{10575}', '\u{1059c}'),
    ('\u{10576}', '\u{1059d}'),
    ('\u{10577}', '\u{1059e}'),
    ('\u{10578}', '\u{1059f}'),
    ('\u{10579}', '\u{105a0}'),
    ('\u{1057a}', '\u{105a1}'),
    ('\u{1057c}', '\u{105a3}'),
    ('\u{1057d}', '\u{105a4}'),
    ('\u{1057e}', '\u{105a5}'),
    ('\u{1057f}', '\u{105a6}'),
    ('\u{10580}', '\u{105a7}'),
    ('\u{10581}', '\u{105a8}'),
    ('\u{10582}', '\u{105a9}'),
    ('\u{10583}', '\u{105aa}'),
    ('\u{10584}', '\u{105ab}'),
    ('\u{10585}', '\u{105ac}'),
    ('\u{10586}', '\u{105ad}'),
    ('\u{10587}', '\u{105ae}'),
    ('\u{10588}', '\u{105af}'),
    ('\u{10589}', '\u{105b0}'),
    ('\u{1058a}', '\u{105b1}'),
    ('\u{1058c}', '\u{105b3}'),
    ('\u{1058d}', '\u{105b4}'),
    ('\u{1058e}', '\u{105b5}'),
    ('\u{1058f}', '\u{105b6}'),
    ('\u{10590}', '\u{105b7}'),
    ('\u{10591}', '\u{105b8}'),
    ('\u{10592}', '\u{105b9}'),
    ('\u{10594}', '\u{105bb}'),
    ('\u{10595}', '\u{105bc}'),
    ('\u{10d50}', '\u{10d70}'),
    ('\u{10d51}', '\u{10d71}'),
    ('\u{10d52}', '\u{10d72}'),
    ('\u{10d53}', '\u{10d73}'),
    ('\u{10d54}', '\u{10d74}'),
    ('\u{10d55}', '\u{10d75}'),
    ('\u{10d56}', '\u{10d76}'),
    ('\u{10d57}', '\u{10d77}'),
    ('\u{10d58}', '\u{10d78}'),
    ('\u{10d59}', '\u{10d79}'),
    ('\u{10d5a}', '\u{10d7a}'),
    ('\u{10d5b}', '\u{10d7b}'),
    ('\u{10d5c}', '\u{10d7c}'),
    ('\u{10d5d}', '\u{10d7d}'),
    ('\u{10d5e}', '\u{10d7e}'),
    ('\u{10d5f}', '\u{10d7f}'),
    ('\u{10d60}', '\u{10d80}'),
    ('\u{10d61}', '\u{10d81}'),
    ('\u{10d62}', '\u{10d82}'),
    ('\u{10d63}', '\u{10d83}'),
    ('\u{10d64}', '\u{10d84}'),
    ('\u{10d65}', '\u{10d85}'),
];

const CORRECTION_PAIRS_PIN_ONLY: &[(char, char)] = &[
    ('\u{a7ce}', '\u{a7cf}'),
    ('\u{a7d2}', '\u{a7d3}'),
    ('\u{a7d4}', '\u{a7d5}'),
    ('\u{a7dd}', '\u{277}'),
    ('\u{a7e2}', '\u{27c}'),
    ('\u{ab6c}', '\u{ab4b}'),
    ('\u{ab6d}', '\u{ab4c}'),
    ('\u{16ea0}', '\u{16ebb}'),
    ('\u{16ea1}', '\u{16ebc}'),
    ('\u{16ea2}', '\u{16ebd}'),
    ('\u{16ea3}', '\u{16ebe}'),
    ('\u{16ea4}', '\u{16ebf}'),
    ('\u{16ea5}', '\u{16ec0}'),
    ('\u{16ea6}', '\u{16ec1}'),
    ('\u{16ea7}', '\u{16ec2}'),
    ('\u{16ea8}', '\u{16ec3}'),
    ('\u{16ea9}', '\u{16ec4}'),
    ('\u{16eaa}', '\u{16ec5}'),
    ('\u{16eab}', '\u{16ec6}'),
    ('\u{16eac}', '\u{16ec7}'),
    ('\u{16ead}', '\u{16ec8}'),
    ('\u{16eae}', '\u{16ec9}'),
    ('\u{16eaf}', '\u{16eca}'),
    ('\u{16eb0}', '\u{16ecb}'),
    ('\u{16eb1}', '\u{16ecc}'),
    ('\u{16eb2}', '\u{16ecd}'),
    ('\u{16eb3}', '\u{16ece}'),
    ('\u{16eb4}', '\u{16ecf}'),
    ('\u{16eb5}', '\u{16ed0}'),
    ('\u{16eb6}', '\u{16ed1}'),
    ('\u{16eb7}', '\u{16ed2}'),
    ('\u{16eb8}', '\u{16ed3}'),
    ('\u{1df40}', '\u{1df41}'),
    ('\u{1df48}', '\u{1df49}'),
    ('\u{1df4a}', '\u{1df4b}'),
    ('\u{1df4d}', '\u{1df4e}'),
    ('\u{1df51}', '\u{1df52}'),
    ('\u{1df68}', '\u{1df69}'),
    ('\u{1df6a}', '\u{1df6b}'),
    ('\u{1df6c}', '\u{1df6d}'),
    ('\u{1df6e}', '\u{1df6f}'),
    ('\u{1df72}', '\u{1df73}'),
    ('\u{1df74}', '\u{1df75}'),
    ('\u{1df76}', '\u{1df77}'),
    ('\u{1df78}', '\u{1df79}'),
    ('\u{1df7a}', '\u{1df7b}'),
    ('\u{1df7c}', '\u{1df7d}'),
    ('\u{1df7e}', '\u{1df7f}'),
];

fn assert_pair_collides(letter: char, partner: char) -> bool {
    let first = format!("{letter}tem.txt");
    let second = format!("{partner}tem.txt");
    let spec = task("t").replace(
        r#""inputs":[]"#,
        &format!(r#""inputs":["{first}","{second}"]"#),
    );
    validate(&run(&[spec]))
        == Err(DagError::CaseCollidingInput {
            task_id: "t".to_string(),
            first_path: first,
            path: second,
        })
}

#[test]
fn fault_case_colliding_correction_pairs() {
    assert_eq!(CORRECTION_PAIRS_EVERYWHERE.len(), 67);
    for &(letter, partner) in CORRECTION_PAIRS_EVERYWHERE {
        assert!(
            assert_pair_collides(letter, partner),
            "pair U+{:04X} / U+{:04X}",
            letter as u32,
            partner as u32,
        );
    }
    assert_eq!(CORRECTION_PAIRS_PIN_ONLY.len(), 48);
    let refused = CORRECTION_PAIRS_PIN_ONLY
        .iter()
        .filter(|&&(letter, partner)| assert_pair_collides(letter, partner))
        .count();
    assert!(
        refused == 0 || refused == CORRECTION_PAIRS_PIN_ONLY.len(),
        "the pin-only pairs refused {refused} of 48, a fold no measured toolchain explains",
    );
}

#[test]
fn fault_first_error_stable() {
    // Simultaneously cyclic and duplicated: the duplicate is
    // reported, because check 2 precedes check 6. The same spec
    // reports the same error on every run.
    let a = task("a").replace(r#""depends_on":[]}"#, r#""depends_on":["a"]}"#);
    let dup = run(&[a.clone(), a]);
    let first = validate(&dup);
    let second = validate(&dup);
    assert_eq!(first, second);
    assert_eq!(
        first,
        Err(DagError::DuplicateTaskId {
            task_id: "a".to_string()
        })
    );

    // Unknown dependency (check 3) beats colliding outputs
    // (check 4).
    let a = task("a")
        .replace(r#""depends_on":[]}"#, r#""depends_on":["ghost"]}"#)
        .replace(r#""outputs":[]"#, r#""outputs":["o.txt"]"#);
    let b = task("b").replace(r#""outputs":[]"#, r#""outputs":["o.txt"]"#);
    assert_eq!(
        validate(&run(&[a, b])),
        Err(DagError::UnknownDependency {
            task_id: "a".to_string(),
            missing: "ghost".to_string()
        })
    );

    // A schema violation (check 1) beats a duplicate id
    // (check 2).
    let bad = task_with("a", r#""surprise":true"#);
    let tasks = run(&[bad, task("a")]);
    assert!(matches!(validate(&tasks), Err(DagError::Schema { .. })));
}

#[test]
fn fault_schema_rejection_table() {
    let rejected: Vec<String> = vec![
        // An unknown task field.
        run(&[task_with("a", r#""surprise":true"#)]),
        // A missing required field.
        run(&[r#"{"task_id":"a","executable":"run","env":{},"inputs":[],"outputs":[],"depends_on":[]}"#.to_string()]),
        // A wrong-typed field.
        run(&[task("a").replace(r#""args":[]"#, r#""args":"none""#)]),
        // An empty task id.
        run(&[task("")]),
        // A task id that is not a single safe path component: the
        // scheduler names the task's sandbox directory with it, so
        // separators and dot components would escape the layout.
        run(&[task("../escape")]),
        run(&[task("a/b")]),
        run(&[task(".")]),
        run(&[task("..")]),
        // A task id whose Win32 stripped form is empty: on
        // Windows it would name the tasks directory itself
        // rather than a sandbox inside it (INV-DAG-10).
        run(&[task("...")]),
        run(&[task(" ")]),
        run(&[task(" .")]),
        run(&[r#"{"task_id":"a\\b","executable":"run","args":[],"env":{},"inputs":[],"outputs":[],"depends_on":[]}"#.to_string()]),
        // An empty executable.
        run(&[task("a").replace(r#""executable":"run""#, r#""executable":"""#)]),
        // A declared fixed-default or runner-managed env key:
        // fixed means fixed, still rejected, and TMPDIR cannot be
        // smuggled into exec_digest before the runner overwrites
        // it at spawn.
        run(&[task("a").replace(r#""env":{}"#, r#""env":{"TZ":"UTC"}"#)]),
        run(&[task("a").replace(r#""env":{}"#, r#""env":{"LC_ALL":"C"}"#)]),
        run(&[task("a").replace(r#""env":{}"#, r#""env":{"SOURCE_DATE_EPOCH":"0"}"#)]),
        run(&[task("a").replace(r#""env":{}"#, r#""env":{"TMPDIR":"/tmp/fake"}"#)]),
        // A declared PATH or HOME: neither is runner-managed,
        // but a declared value would steer the child's own
        // command and file lookups, so both are refused.
        run(&[task("a").replace(r#""env":{}"#, r#""env":{"PATH":"/opt/tools/bin"}"#)]),
        run(&[task("a").replace(r#""env":{}"#, r#""env":{"HOME":"/home/fake"}"#)]),
        // The key comparison runs through the case fold,
        // because environment lookup on Windows is
        // case-insensitive: a declared Path or tz would answer
        // the child's PATH or TZ lookups there.
        run(&[task("a").replace(r#""env":{}"#, r#""env":{"Path":"/opt/tools/bin"}"#)]),
        run(&[task("a").replace(r#""env":{}"#, r#""env":{"home":"/home/fake"}"#)]),
        run(&[task("a").replace(r#""env":{}"#, r#""env":{"tz":"UTC"}"#)]),
        // timeout_ms below 1.
        run(&[task_with("a", r#""timeout_ms":0"#)]),
        run(&[task_with("a", r#""timeout_ms":-5"#)]),
        // A fractional timeout.
        run(&[task_with("a", r#""timeout_ms":1.5"#)]),
        // An unknown top-level field.
        r#"{"tasks":[],"extra":1}"#.to_string(),
        // The tasks field of the wrong type.
        r#"{"tasks":{}}"#.to_string(),
    ];
    for (index, json) in rejected.iter().enumerate() {
        assert!(
            matches!(validate(json), Err(DagError::Schema { .. })),
            "case {index} must be a schema rejection: {json}"
        );
    }

    // Controls: timeout_ms of 1 and MAX_SAFE_INTEGER are accepted,
    // and so is a plain task with no timeout. A task id with dots
    // and dashes inside it is a single component and is accepted.
    assert!(validate(&run(&[task_with("a", r#""timeout_ms":1"#)])).is_ok());
    assert!(validate(&run(&[task_with("a", r#""timeout_ms":9007199254740991"#)])).is_ok());
    assert!(validate(&run(&[task("a")])).is_ok());
    assert!(validate(&run(&[task("a.b-c_d")])).is_ok());
    assert!(validate(r#"{"tasks":[]}"#).is_ok());
}

#[test]
fn fault_duplicate_input() {
    // The same input declared twice in one task (audit finding
    // F5). Outputs reject this shape under check 4; inputs now
    // reject it in check 5, after path validation of the first
    // occurrence.
    let adjacent = task("a").replace(r#""inputs":[]"#, r#""inputs":["in.txt","in.txt"]"#);
    assert_eq!(
        validate(&run(&[adjacent])),
        Err(DagError::DuplicateInput {
            task_id: "a".to_string(),
            path: "in.txt".to_string()
        })
    );

    // The duplicate need not be adjacent in the declared list.
    let separated = task("a").replace(r#""inputs":[]"#, r#""inputs":["a.txt","b.txt","a.txt"]"#);
    assert_eq!(
        validate(&run(&[separated])),
        Err(DagError::DuplicateInput {
            task_id: "a".to_string(),
            path: "a.txt".to_string()
        })
    );

    // Control: distinct inputs in one task validate, and the same
    // input path in two different tasks is ordinary fan-in.
    let distinct = task("a").replace(r#""inputs":[]"#, r#""inputs":["a.txt","b.txt"]"#);
    assert!(validate(&run(&[distinct])).is_ok());
    let fan_in_a = task("a").replace(r#""inputs":[]"#, r#""inputs":["shared.txt"]"#);
    let fan_in_b = task("b").replace(r#""inputs":[]"#, r#""inputs":["shared.txt"]"#);
    assert!(validate(&run(&[fan_in_a, fan_in_b])).is_ok());
}

#[test]
fn fault_case_colliding_paths() {
    // Two outputs in different tasks that differ only in letter
    // case (INV-DAG-7). On a case-insensitive filesystem the pair
    // is one file, so validation refuses it everywhere, naming
    // both paths and both tasks. Before the folded comparison
    // existed this spec validated, so this case fails on the
    // pre-rule behaviour.
    let upper = task("a").replace(r#""outputs":[]"#, r#""outputs":["Report.txt"]"#);
    let lower = task("b").replace(r#""outputs":[]"#, r#""outputs":["report.txt"]"#);
    assert_eq!(
        validate(&run(&[upper, lower])),
        Err(DagError::CaseCollidingOutput {
            first_path: "Report.txt".to_string(),
            path: "report.txt".to_string(),
            first_task: "a".to_string(),
            second_task: "b".to_string()
        })
    );

    // The same refusal inside one task's own outputs.
    let both = task("a").replace(r#""outputs":[]"#, r#""outputs":["A.txt","a.txt"]"#);
    assert_eq!(
        validate(&run(&[both])),
        Err(DagError::CaseCollidingOutput {
            first_path: "A.txt".to_string(),
            path: "a.txt".to_string(),
            first_task: "a".to_string(),
            second_task: "a".to_string()
        })
    );

    // The fold runs over the whole path, so a collision through
    // a directory component alone is refused as well.
    let dir_upper = task("a").replace(r#""outputs":[]"#, r#""outputs":["Data/out.txt"]"#);
    let dir_lower = task("b").replace(r#""outputs":[]"#, r#""outputs":["data/out.txt"]"#);
    assert_eq!(
        validate(&run(&[dir_upper, dir_lower])),
        Err(DagError::CaseCollidingOutput {
            first_path: "Data/out.txt".to_string(),
            path: "data/out.txt".to_string(),
            first_task: "a".to_string(),
            second_task: "b".to_string()
        })
    );

    // Two inputs in one task that differ only in letter case
    // share one materialization directory and are refused the
    // same way, naming the task and both paths.
    let inputs = task("a").replace(r#""inputs":[]"#, r#""inputs":["In.txt","in.txt"]"#);
    assert_eq!(
        validate(&run(&[inputs])),
        Err(DagError::CaseCollidingInput {
            task_id: "a".to_string(),
            first_path: "In.txt".to_string(),
            path: "in.txt".to_string()
        })
    );

    // Control: fold-equal inputs in different tasks validate,
    // because each task materializes its own inputs directory.
    let in_a = task("a").replace(r#""inputs":[]"#, r#""inputs":["Same.txt"]"#);
    let in_b = task("b").replace(r#""inputs":[]"#, r#""inputs":["same.txt"]"#);
    assert!(validate(&run(&[in_a, in_b])).is_ok());

    // Control: outputs that differ in more than letter case
    // validate.
    let one = task("a").replace(r#""outputs":[]"#, r#""outputs":["a.txt"]"#);
    let two = task("b").replace(r#""outputs":[]"#, r#""outputs":["a2.txt"]"#);
    assert!(validate(&run(&[one, two])).is_ok());
}

#[test]
fn fault_ntfs_divergent_colliding_paths() {
    // The NTFS upcase table maps long s to S, final sigma to
    // capital sigma, and dotless i to I, where the Unicode
    // lowercase mapping leaves each of them at itself. A pair
    // of outputs differing only in one of those spellings is
    // one file on NTFS, so the widened fold refuses it like
    // any other case collision (INV-DAG-7). Before the fold
    // was widened these specs validated, so each case fails on
    // the pre-widening behaviour.
    for (first, second) in [
        ("ſong.txt", "song.txt"),
        ("aς.txt", "aσ.txt"),
        ("ıtem.txt", "item.txt"),
    ] {
        let a = task("a").replace(r#""outputs":[]"#, &format!(r#""outputs":["{first}"]"#));
        let b = task("b").replace(r#""outputs":[]"#, &format!(r#""outputs":["{second}"]"#));
        assert_eq!(
            validate(&run(&[a, b])),
            Err(DagError::CaseCollidingOutput {
                first_path: first.to_string(),
                path: second.to_string(),
                first_task: "a".to_string(),
                second_task: "b".to_string()
            }),
            "pair {first} / {second} must be refused"
        );
    }

    // The same refusal for two inputs of one task.
    let inputs = task("a").replace(r#""inputs":[]"#, r#""inputs":["ſong.txt","song.txt"]"#);
    assert_eq!(
        validate(&run(&[inputs])),
        Err(DagError::CaseCollidingInput {
            task_id: "a".to_string(),
            first_path: "ſong.txt".to_string(),
            path: "song.txt".to_string()
        })
    );

    // Control: a lone path carrying one of the divergent
    // letters validates, because the refusal needs a pair.
    let lone = task("a").replace(r#""outputs":[]"#, r#""outputs":["ſong.txt"]"#);
    assert!(validate(&run(&[lone])).is_ok());
}

#[test]
fn fault_upcase_fold_colliding_paths() {
    // The fold runs through the upcase form (INV-DAG-7), so
    // a pair differing only in a letter whose upcase form is
    // a capital its lowercase mapping does not reach is
    // refused like any other case collision. The pairs are
    // enumerated from the upcase table itself: every letter
    // whose fold changes under the general rule appears once
    // as the first spelling, set against the letter it folds
    // to. Under the recorded-divergences fold these specs
    // validated, so each case fails on that behaviour.
    for (first, second) in [
        ("µ.txt", "μ.txt"),
        ("a\u{345}.txt", "aι.txt"),
        ("ϐ.txt", "β.txt"),
        ("ϑ.txt", "θ.txt"),
        ("ϕ.txt", "φ.txt"),
        ("ϖ.txt", "π.txt"),
        ("ϰ.txt", "κ.txt"),
        ("ϱ.txt", "ρ.txt"),
        ("ϵ.txt", "ε.txt"),
        ("ᲀ.txt", "в.txt"),
        ("ᲁ.txt", "д.txt"),
        ("ᲂ.txt", "о.txt"),
        ("ᲃ.txt", "с.txt"),
        ("ᲄ.txt", "т.txt"),
        ("ᲅ.txt", "т.txt"),
        ("ᲆ.txt", "ъ.txt"),
        ("ᲇ.txt", "ѣ.txt"),
        ("ᲈ.txt", "ꙋ.txt"),
        ("ẛ.txt", "ṡ.txt"),
        ("\u{1fbe}.txt", "ι.txt"),
    ] {
        let a = task("a").replace(r#""outputs":[]"#, &format!(r#""outputs":["{first}"]"#));
        let b = task("b").replace(r#""outputs":[]"#, &format!(r#""outputs":["{second}"]"#));
        assert_eq!(
            validate(&run(&[a, b])),
            Err(DagError::CaseCollidingOutput {
                first_path: first.to_string(),
                path: second.to_string(),
                first_task: "a".to_string(),
                second_task: "b".to_string()
            }),
            "pair {first} / {second} must be refused"
        );
    }

    // The same refusal for two inputs of one task.
    let inputs = task("a").replace(r#""inputs":[]"#, r#""inputs":["µ.txt","μ.txt"]"#);
    assert_eq!(
        validate(&run(&[inputs])),
        Err(DagError::CaseCollidingInput {
            task_id: "a".to_string(),
            first_path: "µ.txt".to_string(),
            path: "μ.txt".to_string()
        })
    );

    // Control: a lone path carrying one of the newly folded
    // letters validates, because the refusal needs a pair.
    let lone = task("a").replace(r#""outputs":[]"#, r#""outputs":["µ.txt"]"#);
    assert!(validate(&run(&[lone])).is_ok());
}

#[test]
fn fault_upcase_fold_colliding_task_ids() {
    // Two task ids differing only in a spelling the general
    // fold identifies name one sandbox directory on NTFS, so
    // the fold refuses them like any other case collision
    // (INV-DAG-9).
    for (first, second) in [("µtask", "μtask"), ("ϰtask", "κtask"), ("taϱk", "taρk")] {
        assert_eq!(
            validate(&run(&[task(first), task(second)])),
            Err(DagError::CaseCollidingTaskId {
                first_id: first.to_string(),
                task_id: second.to_string()
            }),
            "pair {first} / {second} must be refused"
        );
    }
}

#[test]
fn fault_ntfs_divergent_env_keys() {
    // A declared env key spelled with a divergent letter names
    // the fixed key it resembles under the NTFS upcase table,
    // so it is refused as that key (INV-DAG-6). Before the
    // comparison was widened these specs validated.
    for key in ["ſource_date_epoch", "tmpdır"] {
        let spec = task("a").replace(r#""env":{}"#, &format!(r#""env":{{"{key}":"0"}}"#));
        assert!(
            matches!(validate(&run(&[spec])), Err(DagError::Schema { .. })),
            "env key {key} must be refused as a schema error"
        );
    }
}

#[test]
fn fault_trailing_colliding_paths() {
    // Two outputs of different tasks that differ only in a
    // trailing space name one file on Windows, where trailing
    // spaces and dots in a component are stripped (INV-DAG-8).
    let first = task("a").replace(r#""outputs":[]"#, r#""outputs":["out.txt "]"#);
    let second = task("b").replace(r#""outputs":[]"#, r#""outputs":["out.txt"]"#);
    assert_eq!(
        validate(&run(&[first, second])),
        Err(DagError::TrailingCollidingOutput {
            first_path: "out.txt ".to_string(),
            path: "out.txt".to_string(),
            first_task: "a".to_string(),
            second_task: "b".to_string()
        })
    );

    // A trailing dot across one task's own two outputs.
    let pair = task("a").replace(r#""outputs":[]"#, r#""outputs":["report.","report"]"#);
    assert_eq!(
        validate(&run(&[pair])),
        Err(DagError::TrailingCollidingOutput {
            first_path: "report.".to_string(),
            path: "report".to_string(),
            first_task: "a".to_string(),
            second_task: "a".to_string()
        })
    );

    // A collision through a directory component alone.
    let left = task("a").replace(r#""outputs":[]"#, r#""outputs":["dir /f.txt"]"#);
    let right = task("b").replace(r#""outputs":[]"#, r#""outputs":["dir/f.txt"]"#);
    assert_eq!(
        validate(&run(&[left, right])),
        Err(DagError::TrailingCollidingOutput {
            first_path: "dir /f.txt".to_string(),
            path: "dir/f.txt".to_string(),
            first_task: "a".to_string(),
            second_task: "b".to_string()
        })
    );

    // A case difference and a trailing space together still
    // name one file on Windows.
    let upper = task("a").replace(r#""outputs":[]"#, r#""outputs":["OUT.txt "]"#);
    let lower = task("b").replace(r#""outputs":[]"#, r#""outputs":["out.txt"]"#);
    assert_eq!(
        validate(&run(&[upper, lower])),
        Err(DagError::TrailingCollidingOutput {
            first_path: "OUT.txt ".to_string(),
            path: "out.txt".to_string(),
            first_task: "a".to_string(),
            second_task: "b".to_string()
        })
    );

    // Two inputs in one task that differ only in a trailing
    // dot are refused the same way.
    let inputs = task("a").replace(r#""inputs":[]"#, r#""inputs":["in.txt.","in.txt"]"#);
    assert_eq!(
        validate(&run(&[inputs])),
        Err(DagError::TrailingCollidingInput {
            task_id: "a".to_string(),
            first_path: "in.txt.".to_string(),
            path: "in.txt".to_string()
        })
    );

    // Control: a lone output carrying a trailing dot
    // validates, because the refusal needs a pair.
    let lone = task("a").replace(r#""outputs":[]"#, r#""outputs":["solo."]"#);
    assert!(validate(&run(&[lone])).is_ok());

    // Control: outputs that differ in more than the trailing
    // characters validate.
    let apart = task("a").replace(r#""outputs":[]"#, r#""outputs":["a.txt","a.txt.bak"]"#);
    assert!(validate(&run(&[apart])).is_ok());
}

#[test]
fn fault_stripped_to_empty_path_components() {
    // A declared path whose component is made only of spaces
    // and dots names the component's parent directory on
    // Windows, where Win32 strips the component to nothing
    // (INV-DAG-11). Refused as an invalid path in every
    // position, for inputs and outputs alike.
    for (declared, needle, replacement) in [
        ("...", r#""outputs":[]"#, r#""outputs":["..."]"#),
        ("a/.../b", r#""outputs":[]"#, r#""outputs":["a/.../b"]"#),
        ("x/...", r#""outputs":[]"#, r#""outputs":["x/..."]"#),
        (" ", r#""inputs":[]"#, r#""inputs":[" "]"#),
        ("a/ /b", r#""inputs":[]"#, r#""inputs":["a/ /b"]"#),
    ] {
        let spec = task("a").replace(needle, replacement);
        match validate(&run(&[spec])) {
            Err(DagError::InvalidPath { task_id, source }) => {
                assert_eq!(task_id, "a");
                assert_eq!(source.kind(), PathErrorKind::StrippedToEmpty);
                assert_eq!(source.declared(), declared);
            }
            other => panic!("path {declared} must be refused as invalid, got {other:?}"),
        }
    }

    // Control: components that merely contain spaces or dots
    // name files and validate.
    let apart = task("a").replace(r#""outputs":[]"#, r#""outputs":["a b/c.d"]"#);
    assert!(validate(&run(&[apart])).is_ok());
}

#[test]
fn fault_blank_executable() {
    // A whitespace-only executable names nothing the runner
    // could resolve, so the schema refuses it upfront rather
    // than failing the task at run time. The spellings are
    // JSON escapes on purpose: the parser decodes them to a
    // space and a tab before the check sees them.
    for spelling in [r#""executable":" ""#, r#""executable":"\t""#] {
        let spec = task("a").replace(r#""executable":"run""#, spelling);
        assert!(
            matches!(validate(&run(&[spec])), Err(DagError::Schema { .. })),
            "blank executable must be refused as a schema error"
        );
    }
}

#[test]
fn fault_case_colliding_task_ids() {
    // Two task ids that differ only in letter case share one
    // sandbox directory on a case-insensitive filesystem,
    // because each task's sandbox is named by its id
    // (INV-DAG-9).
    assert_eq!(
        validate(&run(&[task("Build"), task("build")])),
        Err(DagError::CaseCollidingTaskId {
            first_id: "Build".to_string(),
            task_id: "build".to_string()
        })
    );

    // Control: ids that differ in more than letter case
    // validate.
    assert!(validate(&run(&[task("Build"), task("build2")])).is_ok());
}

#[test]
fn fault_ntfs_divergent_colliding_task_ids() {
    // Two task ids differing only in a divergent spelling name
    // one sandbox directory on NTFS, so the widened fold
    // refuses them like any other case collision (INV-DAG-9).
    assert_eq!(
        validate(&run(&[task("taſk"), task("task")])),
        Err(DagError::CaseCollidingTaskId {
            first_id: "taſk".to_string(),
            task_id: "task".to_string()
        })
    );
}

#[test]
fn fault_trailing_colliding_task_ids() {
    // Two task ids that differ only in trailing spaces or
    // dots name one sandbox directory on Windows, because
    // Win32 strips those characters from a path component
    // and each task's sandbox is named by its id
    // (INV-DAG-10).
    assert_eq!(
        validate(&run(&[task("build"), task("build ")])),
        Err(DagError::TrailingCollidingTaskId {
            first_id: "build".to_string(),
            task_id: "build ".to_string()
        })
    );
    assert_eq!(
        validate(&run(&[task("build"), task("build.")])),
        Err(DagError::TrailingCollidingTaskId {
            first_id: "build".to_string(),
            task_id: "build.".to_string()
        })
    );

    // The comparison folds case as well: ids differing in
    // both letter case and trailing characters are refused
    // under this invariant, because check 2 reaches the
    // folded comparison first only for pure case pairs.
    assert_eq!(
        validate(&run(&[task("Build"), task("build ")])),
        Err(DagError::TrailingCollidingTaskId {
            first_id: "Build".to_string(),
            task_id: "build ".to_string()
        })
    );

    // Control: ids that differ in more than trailing spaces,
    // dots, and letter case validate.
    assert!(validate(&run(&[task("build"), task("build 2")])).is_ok());
}
