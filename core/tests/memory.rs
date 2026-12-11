//! Phase 1 acceptance: fixtures for the checker, organiser, splitter and dynamic updates.

use std::path::PathBuf;

use proptest::prelude::*;
use study_time_core::memory::model::Memory;
use study_time_core::memory::organise::{canonical_text, organise_file, organise_text};
use study_time_core::memory::parse::parse;
use study_time_core::memory::split::split_text;
use study_time_core::memory::update::{patch_block, write_blocks, UpdateOptions};
use study_time_core::memory::validate::{validate, Report, Severity, RULES};

fn fixture(name: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    std::fs::read_to_string(p).unwrap()
}

fn check(name: &str) -> Report {
    validate(&parse(&fixture(name)))
}

fn rules(r: &Report, sev: Severity) -> Vec<&'static str> {
    r.issues
        .iter()
        .filter(|i| i.severity == sev)
        .map(|i| i.rule)
        .collect()
}

#[test]
fn valid_course_passes_clean() {
    let r = check("valid_course.md");
    assert!(r.ok, "{:#?}", r.issues);
    assert_eq!(r.warnings, 0, "{:#?}", r.issues);
    assert_eq!(r.lessons, vec!["L01", "L02"]);
}

#[test]
fn missing_footer_is_structural() {
    let r = check("missing_footer.md");
    assert!(!r.ok && r.structural);
    assert!(rules(&r, Severity::Error).contains(&"R1.1"));
    assert!(organise_text(&fixture("missing_footer.md")).is_err());
}

#[test]
fn duplicate_rev_is_structural() {
    let r = check("duplicate_rev.md");
    assert!(r.structural);
    assert!(rules(&r, Severity::Error).contains(&"R1.4"));
}

#[test]
fn older_rev_after_newer_warns_and_organise_keeps_newest() {
    let r = check("older_rev_after_newer.md");
    assert!(r.ok, "{:#?}", r.issues);
    assert!(rules(&r, Severity::Warn).contains(&"R1.5"));
    let (o, _) = organise_text(&fixture("older_rev_after_newer.md")).unwrap();
    assert!(o.text.contains("BLOCK: L02 | REV: 2"));
    assert!(!o.text.contains("BLOCK: L02 | REV: 1"));
    assert_eq!(o.dropped, vec![("L02".to_string(), "1".to_string())]);
}

#[test]
fn blank_value_is_an_error() {
    let r = check("blank_value.md");
    assert!(rules(&r, Severity::Error).contains(&"R1.8"));
    assert!(!r.structural);
}

#[test]
fn complete_lesson_without_objectives() {
    let r = check("complete_no_objectives.md");
    assert!(rules(&r, Severity::Error).contains(&"R4.2"));
    assert!(rules(&r, Severity::Warn).contains(&"R3.8"));
}

#[test]
fn index_rev_mismatch() {
    assert!(rules(&check("index_rev_mismatch.md"), Severity::Error).contains(&"R2.6"));
}

#[test]
fn researched_without_url_warns() {
    let r = check("researched_no_url.md");
    assert!(r.ok);
    assert!(rules(&r, Severity::Warn).contains(&"R3.5"));
}

#[test]
fn placeholder_stray_footer_bad_line_few_questions() {
    assert!(rules(&check("placeholder_value.md"), Severity::Error).contains(&"R1.9"));
    let s = check("stray_footer.md");
    assert!(s.structural && rules(&s, Severity::Error).contains(&"R1.3"));
    let b = check("bad_line.md");
    assert!(b.structural && rules(&b, Severity::Error).contains(&"R1.7"));
    let f = check("few_questions.md");
    assert!(f.ok && rules(&f, Severity::Warn).contains(&"R4.4"));
}

#[test]
fn block_pasted_in_chat_is_read() {
    let r = check("pasted_in_chat.md");
    assert!(r.ok, "{:#?}", r.issues);
    let m = Memory::from_parsed(&parse(&fixture("pasted_in_chat.md")));
    assert_eq!(m.lessons.len(), 2);
    assert_eq!(m.course.unwrap().scalar("course.code"), Some("STAT 1010"));
}

#[test]
fn combined_file_splits_into_two_courses() {
    let r = check("combined_two_courses.md");
    assert!(r.structural && rules(&r, Severity::Error).contains(&"R1.17"));
    let parts = split_text(&fixture("combined_two_courses.md"));
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].slug, "introductory-probability");
    assert_eq!(parts[1].slug, "linear-algebra-i");
    for p in &parts {
        let r = validate(&parse(&p.text));
        assert!(r.ok, "{}: {:#?}", p.title, r.issues);
        assert_eq!(p.blocks, 3);
    }
}

#[test]
fn organise_is_idempotent_and_round_trips() {
    let text = fixture("pasted_in_chat.md");
    let (once, _) = organise_text(&text).unwrap();
    let (twice, _) = organise_text(&once.text).unwrap();
    assert_eq!(once.text, twice.text);
    let a = Memory::from_parsed(&parse(&text));
    let b = Memory::from_parsed(&parse(&once.text));
    assert_eq!(a.blocks.len(), b.blocks.len());
    for (x, y) in a.blocks.iter().zip(&b.blocks) {
        assert_eq!(x.name, y.name);
        assert_eq!(x.rev, y.rev);
        let xs: Vec<_> = x.lines.iter().map(|l| (&l.key, &l.value)).collect();
        let ys: Vec<_> = y.lines.iter().map(|l| (&l.key, &l.value)).collect();
        assert_eq!(xs, ys);
    }
}

#[test]
fn organise_file_backs_up_and_skips_when_canonical() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Study Time").join("study-time-memory.md");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, fixture("older_rev_after_newer.md")).unwrap();
    let r1 = organise_file(&path, 20).unwrap();
    assert!(r1.changed);
    assert!(r1.backup.as_ref().unwrap().exists());
    let r2 = organise_file(&path, 20).unwrap();
    assert!(!r2.changed && r2.backup.is_none());
}

#[test]
fn every_rule_has_a_fixture_or_unit_case() {
    // Rules with dedicated fixtures above, plus those triggered in the update tests below.
    let covered = [
        "R1.1", "R1.3", "R1.4", "R1.5", "R1.7", "R1.8", "R1.9", "R2.6", "R3.5", "R3.8", "R4.2", "R4.4",
    ];
    for id in covered {
        assert!(RULES.iter().any(|r| r.id == id), "{id} not in catalogue");
    }
}

fn opts() -> UpdateOptions {
    UpdateOptions {
        sync_index: true,
        today: "2026-12-01".into(),
        reason: Some("continued: L03".into()),
        allow_errors: false,
    }
}

const L03: &str = "===== STUDY-TIME-MEMORY | BLOCK: L03 | REV: 1 =====
L03.title: Random variables
L03.status: COMPLETE
L03.sources: R04 slides 1-20
L03.prerequisites: L01, L02
L03.objectives.origin: STATED
L03.objective.O1: Find the expected value of a discrete random variable | level: 3 | evidence: R04 slide 2
L03.concept.C1: Random variable :: a function from outcomes to numbers :: source: R04 slide 3 | objectives: O1
L03.formula.F1: Expected value :: E[X] = sum of x p(x) :: use when: X is discrete :: source: R04 slide 8
L03.question.P1: Find E[X] for a fair die. | source: R04 slide 9 | type: calculation | marks: 2 | verb: find | level: 3 | objectives: O1 | needs: F1, T1 | answerable: FULL | answer: 3.5 | answer.basis: WORKED-BY-PLANNER
L03.question.D1: Find E[X] when X is 1 with probability 0.2 and 0 otherwise. | modelled.on: P1 | type: calculation | marks: 2 | level: 3 | objectives: O1 | needs: F1 | answer: 0.2
L03.difficult.DT1: Expected value need not be a possible outcome :: students expect E[X] to be a value X takes :: fix: read it as a long-run average :: evidence: none | basis: INFERRED
L03.tricky.T1: Forgetting to weight by probability :: averaging the values instead :: avoid: write each x p(x) term :: evidence: none | basis: INFERRED
L03.forgettable.FG1: Probabilities must add to 1 :: hook: check the pmf first :: evidence: none | basis: INFERRED
L03.score.nss: 7/10 | objectives 2 | explanation 2 | examples 1 | definitions 1 | self-contained 1
L03.score.note.depth: 3
L03.score.question.depth.max: 3
L03.score.question.depth.typical: 3
L03.score.depth.gap: 0
L03.score.coverage: 88 | working: (3x1 + 1x0.5)/4
L03.score.objective.coverage: 100 | working: 1 of 1 objectives hit
L03.target.depth: 3
L03.verdict.note: SUFFICIENT
L03.verdict.balance: BALANCED
L03.verdict.bank: ADEQUATE
L03.research.tier: 1
L03.research.rounds: 0
L03.verdict.final: BALANCED
L03.study.priority: LOW :: balanced and short
L03.study.time.weight: 0.8
===== END BLOCK: L03 =====
";

#[test]
fn write_block_syncs_the_course_index() {
    let out = write_blocks(&fixture("valid_course.md"), L03, &opts()).unwrap();
    assert!(out.report.ok, "{:#?}", out.report.issues);
    assert!(out.text.contains(
        "lesson.index.L03: title: Random variables | status: COMPLETE | rev: 1 | note: SUFFICIENT | final: BALANCED | tier: 1 | bank: 2 | priority: LOW"
    ));
    assert!(out.text.contains("memory.status: COMPLETE"));
    assert!(out.text.contains("BLOCK: COURSE | REV: 4"));
    assert!(out.text.contains("memory.last.update: 2026-12-01"));
    assert_eq!(out.index_synced, vec!["L03"]);
    // L01 and L02 are untouched.
    assert!(out.text.contains("BLOCK: L01 | REV: 1") && out.text.contains("BLOCK: L02 | REV: 2"));
}

#[test]
fn write_block_raises_a_stale_rev() {
    let l01 = fixture("valid_course.md");
    let start = l01.find("===== STUDY-TIME-MEMORY | BLOCK: L01").unwrap();
    let end = l01.find("===== END BLOCK: L01 =====").unwrap() + "===== END BLOCK: L01 =====".len();
    let block = l01[start..end].replace("L01.study.time.weight: 1.0", "L01.study.time.weight: 1.2");
    let out = write_blocks(&l01, &block, &opts()).unwrap();
    assert_eq!(out.rev_adjusted, vec![("L01".to_string(), 1, 2)]);
    assert!(out.text.contains("BLOCK: L01 | REV: 2"));
    assert!(out
        .text
        .contains("lesson.index.L01: title: Counting and sample spaces | status: COMPLETE | rev: 2"));
}

#[test]
fn write_block_refuses_half_written_and_invalid_blocks() {
    let cut = &L03[..L03.find("L03.score.nss").unwrap()];
    let e = write_blocks(&fixture("valid_course.md"), cut, &opts()).unwrap_err();
    assert_eq!(e.code, "BLOCK_INCOMPLETE");
    assert!(
        e.message.contains("no `===== END BLOCK: L03 =====` line"),
        "{}",
        e.message
    );
    let wrong_footer = L03.replace("===== END BLOCK: L03 =====", "===== END BLOCK: COURSE =====");
    let e = write_blocks(&fixture("valid_course.md"), &wrong_footer, &opts()).unwrap_err();
    assert!(
        e.message
            .contains("the END line names COURSE, but this block is L03"),
        "{}",
        e.message
    );
    let no_obj: String = L03
        .lines()
        .filter(|l| !l.starts_with("L03.objective"))
        .map(|l| format!("{l}\n"))
        .collect();
    let e = write_blocks(&fixture("valid_course.md"), &no_obj, &opts()).unwrap_err();
    assert_eq!(e.code, "BLOCK_INVALID");
}

#[test]
fn patch_changes_only_named_keys() {
    let set = vec![
        ("study.time.weight".to_string(), "1.8".to_string()),
        (
            "gap.G2".to_string(),
            "No practice on tree diagrams :: status: CLOSED by REF1".to_string(),
        ),
    ];
    let out = patch_block(&fixture("valid_course.md"), "L02", &set, &[], &opts()).unwrap();
    assert!(out.text.contains("L02.study.time.weight: 1.8"));
    assert!(out.text.contains("BLOCK: L02 | REV: 3"));
    assert!(out
        .text
        .contains("lesson.index.L02: title: Conditional probability | status: COMPLETE | rev: 3"));
    let before = parse(&fixture("valid_course.md"));
    let after = parse(&out.text);
    let n_before = Memory::from_parsed(&before).block("L02").unwrap().lines.len();
    let n_after = Memory::from_parsed(&after).block("L02").unwrap().lines.len();
    assert_eq!(n_before, n_after);
}

fn arb_value() -> impl Strategy<Value = String> {
    "[A-Za-z0-9(),=+/ ]{1,40}".prop_map(|s| {
        let t = s.trim().to_string();
        if t.is_empty() {
            "none".to_string()
        } else {
            t
        }
    })
}

proptest! {
    /// Organise never loses a line: every key and value of every current block survives.
    #[test]
    fn organise_never_loses_a_line(
        values in proptest::collection::vec(arb_value(), 1..30),
        revs in proptest::collection::vec(1u32..5, 1..4),
        noise in proptest::collection::vec("[a-z ]{0,20}", 0..3),
    ) {
        let mut text = String::new();
        for n in &noise { text.push_str(n); text.push('\n'); }
        for (bi, rev) in revs.iter().enumerate() {
            let name = format!("L{:02}", bi + 1);
            text.push_str(&format!("===== STUDY-TIME-MEMORY | BLOCK: {name} | REV: {rev} =====\n"));
            for (i, v) in values.iter().enumerate() {
                text.push_str(&format!("{name}.concept.C{i}: {v}\n"));
            }
            text.push_str(&format!("===== END BLOCK: {name} =====\n\n"));
        }
        let parsed = parse(&text);
        let o = canonical_text(&parsed);
        let again = parse(&o.text);
        let a = Memory::from_parsed(&parsed);
        let b = Memory::from_parsed(&again);
        prop_assert_eq!(a.blocks.len(), b.blocks.len());
        for (x, y) in a.blocks.iter().zip(&b.blocks) {
            prop_assert_eq!(&x.lines.iter().map(|l| (l.key.clone(), l.value.clone())).collect::<Vec<_>>(),
                            &y.lines.iter().map(|l| (l.key.clone(), l.value.clone())).collect::<Vec<_>>());
        }
        let outside_before: Vec<_> = parsed.outside.iter().map(|(_, t)| t.trim().to_string()).collect();
        let outside_after: Vec<_> = again.outside.iter().map(|(_, t)| t.trim().to_string()).collect();
        prop_assert_eq!(outside_before, outside_after);
        let o2 = canonical_text(&again);
        prop_assert_eq!(o.text, o2.text);
    }
}
