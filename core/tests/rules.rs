//! Every validator rule has a passing fixture (valid_course.md) and a failing case here.

use std::collections::BTreeSet;
use std::path::PathBuf;

use study_time_core::memory::parse::parse;
use study_time_core::memory::validate::{validate, RULES};

fn valid() -> String {
    std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/valid_course.md"))
        .unwrap()
        .replace("\r\n", "\n")
}

fn drop_line(v: &str, prefix: &str) -> String {
    v.lines()
        .filter(|l| !l.starts_with(prefix))
        .map(|l| format!("{l}\n"))
        .collect()
}

fn once(v: &str, from: &str, to: &str) -> String {
    assert!(v.contains(from), "mutation target not found: {from}");
    v.replacen(from, to, 1)
}

#[test]
fn each_rule_fails_on_its_mutation_and_passes_on_the_valid_fixture() {
    let v = valid();
    let clean = validate(&parse(&v));
    assert!(clean.issues.is_empty(), "{:#?}", clean.issues);

    let l01_start = v.find("===== STUDY-TIME-MEMORY | BLOCK: L01").unwrap();
    let l01_end = v.find("===== END BLOCK: L01 =====").unwrap() + 26;
    let l01 = &v[l01_start..l01_end];
    let course_end = v.find("===== END BLOCK: COURSE =====").unwrap() + 29;

    let cases: Vec<(&str, String)> = vec![
        ("R1.1", v[..v.find("L02.question.D1").unwrap()].to_string()),
        ("R1.2", once(&v, "===== END BLOCK: L01 =====", "===== END BLOCK: L09 =====")),
        ("R1.3", format!("{v}\n===== END BLOCK: L09 =====\n")),
        ("R1.4", format!("{v}\n{}\n", l01.replace("Counting and sample spaces", "Edited"))),
        ("R1.5", format!("{v}\n{}\n", l01.replace("BLOCK: L01 | REV: 1", "BLOCK: L01 | REV: 0").replace("REV: 0", "REV: 1")).replace(&v, &v.replacen("BLOCK: L01 | REV: 1", "BLOCK: L01 | REV: 2", 1).replace("lesson.index.L01: title: Counting and sample spaces | status: COMPLETE | rev: 1", "lesson.index.L01: title: Counting and sample spaces | status: COMPLETE | rev: 2"))),
        ("R1.6", once(&v, "BLOCK: L01 | REV: 1", "BLOCK: L01 | REV: one")),
        ("R1.7", once(&v, "L01.status: COMPLETE\n", "L01.status: COMPLETE\nnot a key value line\n")),
        ("R1.8", once(&v, "course.level: Year 1 undergraduate", "course.level:")),
        ("R1.9", once(&v, "L01.prerequisites: none", "L01.prerequisites: as before")),
        ("R1.10", once(&v, "L01.status: COMPLETE\n", "L01.status: COMPLETE\nL01.title: Again\n")),
        ("R1.11", once(&v, "L01.status: COMPLETE\n", "L01.status: COMPLETE\nL02.extra: misplaced\n")),
        ("R1.12", format!("{v}\n===== STUDY-TIME-MEMORY | BLOCK: NOTES | REV: 1 =====\nNOTES.x: y\n===== END BLOCK: NOTES =====\n")),
        ("R1.13", v[course_end..].to_string()),
        ("R1.14", "no memory here".to_string()),
        ("R1.15", once(&v, "url: https://example.edu/stat1010/outline", "url: <full URL of the page>")),
        ("R1.16", format!("{v}\n===== STUDY-TIME-MEMORY | BLOCK: L04 REV 1 =====\n")),
        ("R1.17", format!("{v}\n{}", v.replace("Introductory Probability", "Linear Algebra I").replace("REV: ", "REV: 1"))),
        ("R2.1", drop_line(&v, "course.level:")),
        ("R2.2", once(&v, "study-time/1", "study-time/2")),
        ("R2.3", once(&v, "memory.status: IN-PROGRESS", "memory.status: COMPLETE")),
        ("R2.4", once(&v, "memory.last.mode: STANDARD", "memory.last.mode: FAST")),
        ("R2.5", once(&v, "tier: 1 | bank: 5 | priority: MED", "tier: 1 | priority: MED")),
        ("R2.6", once(&v, "status: COMPLETE | rev: 2", "status: COMPLETE | rev: 1")),
        ("R2.7", drop_line(&v, "lesson.index.L01:")),
        ("R2.8", once(&v, "tier: 1 | bank: 5", "tier: 1 | bank: 9")),
        ("R2.9", once(&v, "type: LECTURE-NOTE | covers: L01", "type: NOTES | covers: L01")),
        ("R2.10", once(&v, "course.objectives.origin: DERIVED", "course.objectives.origin: GUESSED")),
        ("R3.1", drop_line(&v, "L01.sources:")),
        ("R3.2", once(&v, "L01.status: COMPLETE", "L01.status: PENDING")),
        ("R3.3", once(&v, "marks: 3 | verb: compute | level: 3", "marks: 3 | level: 3")),
        ("R3.4", once(&v, "hook: there is exactly one way to arrange nothing :: evidence: none | basis: INFERRED", "hook: there is exactly one way to arrange nothing")),
        ("R3.5", once(&v, "evidence: https://example.edu/stat1010/common-mistakes", "evidence: a forum post")),
        ("R3.6", once(&v, "marks: 3 | verb: compute | level: 3", "marks: 3 | verb: compute | level: 9")),
        ("R3.7", once(&v, "| url: https://math.stackexchange.com/questions/1000002 | site", "| site")),
        ("R3.8", once(&v, "level: 3 | objectives: O2 | needs: F1, T1", "level: 3 | objectives: O9 | needs: F1, T1")),
        ("R3.9", once(&v, "L01.study.time.weight: 1.0", "L01.study.time.weight: 3.0")),
        ("R3.10", once(&v, "L01.study.priority: MED :: balanced lesson with one researched trap", "L01.study.priority: MED")),
        ("R3.11", once(&v, "L01.status: COMPLETE\n", "L01.status: COMPLETE\nL01.emphasis.C1: Duplicate ID :: signal: bold :: source: R01\n")),
        ("R4.1", drop_line(&v, "L01.concept.")),
        ("R4.2", drop_line(&v, "L01.objective.")),
        ("R4.4", drop_line(&v, "L01.question.D1:")),
        ("R4.5", once(&once(&v, "needs: F1, T1 | answerable", "needs: F1 | answerable"), "needs: F2, T1", "needs: F2")),
        ("R4.6", drop_line(&drop_line(&v, "L01.difficult."), "L01.forgettable.")),
        ("R4.7", drop_line(&v, "L01.research.rounds:")),
    ];

    // Empty markers are valid values, not missing URLs.
    let empty_refs = once(&v, "course.reference.G1: Probability course outline | url: https://example.edu/stat1010/outline | site: example.edu | list: VETTED | used.for: course objectives | opened: YES", "course.reference.G1: none");
    let r = validate(&parse(&empty_refs));
    assert!(r.issues.is_empty(), "{:#?}", r.issues);

    let mut covered = BTreeSet::new();
    for (rule, text) in &cases {
        let r = validate(&parse(text));
        assert!(
            r.issues.iter().any(|i| i.rule == *rule),
            "{rule} not raised; got {:?}",
            r.issues.iter().map(|i| i.rule).collect::<Vec<_>>()
        );
        covered.insert(*rule);
    }
    let all: BTreeSet<&str> = RULES.iter().map(|r| r.id).collect();
    let missing: Vec<_> = all.difference(&covered).collect();
    assert!(missing.is_empty(), "rules without a failing case: {missing:?}");
}
