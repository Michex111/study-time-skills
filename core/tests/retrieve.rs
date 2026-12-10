//! Token-efficient reads, delta reads and one course per chat.

use std::path::PathBuf;

use chrono::{TimeZone, Utc};
use study_time_core::index::{index_file, IndexOptions};
use study_time_core::retrieve::{course_status, get, outline, search, GetRequest};
use study_time_core::session;
use study_time_core::store::Store;
use study_time_core::util::estimate_tokens;

fn setup() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/valid_course.md");
    let p = dir.path().join("Stats").join("study-time-memory.md");
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::copy(src, &p).unwrap();
    let store = Store::open_in_memory().unwrap();
    let now = Utc.with_ymd_and_hms(2026, 12, 1, 9, 0, 0).unwrap();
    index_file(
        &store,
        &p,
        &IndexOptions {
            organise: true,
            keep_backups: 5,
            force: false,
            now,
        },
    )
    .unwrap();
    (dir, store)
}

fn now() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 1, 10, 0, 0).unwrap()
}

fn req(scope: &[&str], parts: &[&str]) -> GetRequest {
    GetRequest {
        course_id: "stat-1010".into(),
        scope: scope.iter().map(|s| s.to_string()).collect(),
        parts: parts.iter().map(|s| s.to_string()).collect(),
        ..Default::default()
    }
}

#[test]
fn get_returns_only_requested_parts() {
    let (_d, store) = setup();
    let r = get(&store, &req(&["L2"], &["objectives", "tricky"]), None, now()).unwrap();
    assert!(r.text.starts_with("## L02 (REV 2)\n"));
    assert_eq!(
        r.text.lines().filter(|l| l.starts_with("L02.objective.")).count(),
        2
    );
    assert_eq!(r.text.lines().filter(|l| l.starts_with("L02.tricky.")).count(), 1);
    assert!(!r.text.contains("L02.question"));
    assert!(!r.text.contains("L01."));
}

#[test]
fn presets_and_items_are_much_smaller_than_the_file() {
    let (_d, store) = setup();
    let file = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/valid_course.md"),
    )
    .unwrap();
    let whole = estimate_tokens(&file);
    let quiz = get(
        &store,
        &GetRequest {
            preset: Some("quiz".into()),
            ..req(&["L01"], &[])
        },
        None,
        now(),
    )
    .unwrap();
    assert!(
        quiz.tokens_est * 2 < whole,
        "quiz {} vs whole {whole}",
        quiz.tokens_est
    );
    let gate = get(
        &store,
        &GetRequest {
            preset: Some("gate".into()),
            ..req(&[], &[])
        },
        None,
        now(),
    )
    .unwrap();
    assert!(gate.text.contains("lesson.index.L03"));
    assert!(!gate.text.contains("L01.title"));
    let one = get(&store, &req(&["L02.T1", "L01.P1"], &[]), None, now()).unwrap();
    assert_eq!(one.text.lines().filter(|l| !l.starts_with("##")).count(), 2);
    let out = outline(&store, "stat-1010").unwrap();
    assert!(estimate_tokens(&out) < 200, "{out}");
    assert!(out.contains("L03 PENDING"));
}

#[test]
fn omit_fields_brief_budget_and_offset() {
    let (_d, store) = setup();
    let r = get(
        &store,
        &GetRequest {
            omit_fields: vec!["evidence".into(), "basis".into()],
            ..req(&["L01"], &["trouble"])
        },
        None,
        now(),
    )
    .unwrap();
    assert!(!r.text.contains("evidence:") && !r.text.contains("basis:"));
    assert!(r.text.contains("avoid:"));
    let b = get(
        &store,
        &GetRequest {
            brief: true,
            ..req(&["L01"], &["concepts"])
        },
        None,
        now(),
    )
    .unwrap();
    assert!(b.text.contains("L01.concept.C1: Sample space\n"));

    let full = get(&store, &req(&["L01", "L02"], &["all"]), None, now()).unwrap();
    let mut collected = String::new();
    let mut offset = 0;
    loop {
        let page = get(
            &store,
            &GetRequest {
                max_tokens: Some(300),
                offset,
                ..req(&["L01", "L02"], &["all"])
            },
            None,
            now(),
        )
        .unwrap();
        assert!(page.tokens_est <= 330);
        collected.push_str(&page.text);
        match page.next_offset {
            Some(n) => offset = n,
            None => break,
        }
    }
    let strip = |s: &str| {
        s.lines()
            .filter(|l| !l.starts_with("##"))
            .map(String::from)
            .collect::<Vec<_>>()
    };
    assert_eq!(strip(&collected), strip(&full.text));
}

#[test]
fn delta_reads_skip_content_already_sent() {
    let (_d, store) = setup();
    let sid = "chat-1";
    session::check_course(&store, sid, "stat-1010", true, now()).unwrap();
    let first = get(
        &store,
        &req(&["L01"], &["objectives", "questions"]),
        Some(sid),
        now(),
    )
    .unwrap();
    assert!(first.unchanged.is_empty());
    let second = get(
        &store,
        &req(&["L01"], &["objectives", "questions", "tricky"]),
        Some(sid),
        now(),
    )
    .unwrap();
    assert_eq!(second.unchanged.len(), 2);
    assert!(second.text.contains("L01.tricky.T1") && !second.text.contains("L01.objective"));
    assert!(second.tokens_saved > 0);
    let refreshed = get(
        &store,
        &GetRequest {
            refresh: true,
            ..req(&["L01"], &["objectives"])
        },
        Some(sid),
        now(),
    )
    .unwrap();
    assert!(refreshed.text.contains("L01.objective.O1"));
    let info = session::info(&store, sid).unwrap().unwrap();
    assert!(info.saved_tokens > 0 && info.served_tokens > 0);
}

#[test]
fn one_course_per_chat() {
    let (dir, store) = setup();
    let other = dir.path().join("Algebra").join("study-time-memory.md");
    std::fs::create_dir_all(other.parent().unwrap()).unwrap();
    let text = std::fs::read_to_string(dir.path().join("Stats").join("study-time-memory.md"))
        .unwrap()
        .replace("Introductory Probability", "Linear Algebra I")
        .replace("STAT 1010", "MATH 1200");
    std::fs::write(&other, text).unwrap();
    index_file(
        &store,
        &other,
        &IndexOptions {
            organise: false,
            keep_backups: 5,
            force: false,
            now: now(),
        },
    )
    .unwrap();

    session::check_course(&store, "chat-A", "stat-1010", true, now()).unwrap();
    let e = session::check_course(&store, "chat-A", "math-1200", true, now()).unwrap_err();
    assert_eq!(e.code, "SESSION_COURSE_MISMATCH");
    assert!(e.message.contains("Introductory Probability") && e.message.contains("Linear Algebra I"));
    // Another chat can use the other course; with enforcement off any course is accepted.
    session::check_course(&store, "chat-B", "math-1200", true, now()).unwrap();
    session::check_course(&store, "chat-A", "math-1200", false, now()).unwrap();
}

#[test]
fn search_and_status() {
    let (_d, store) = setup();
    let hits = search(&store, "stat-1010", "Bayes rule denominator", &[], 5).unwrap();
    assert!(!hits.is_empty());
    assert!(
        hits.iter().all(|h| h.lesson == "L02" || h.lesson == "COURSE"),
        "{hits:?}"
    );
    let st = course_status(&store, "stat-1010").unwrap();
    assert_eq!(st.lessons.len(), 3);
    assert!(st.lessons[0].planned && !st.lessons[2].planned);
    assert_eq!(st.open_gaps.len(), 1);
    assert_eq!(st.open_gaps[0].lesson_id, "L02");
    assert_eq!(st.resources.len(), 4);
    assert_eq!(st.top_difficulties.len(), 2);
}
