//! Phase 4 acceptance: 5 quizzes over 3 weeks on the fixture course, with a fixed clock.
//! Expected values are worked out by hand in the comments from the plan's rules.

use std::path::PathBuf;

use chrono::{DateTime, TimeZone, Utc};
use serde_json::json;
use study_time_core::analytics::{self, AnalyticsConfig};
use study_time_core::history::{self, ActivityInput, AttemptInput, AttemptItemInput};
use study_time_core::index::{index_file, IndexOptions};
use study_time_core::retrieve::course_status;
use study_time_core::store::Store;

fn at(m: u32, d: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, m, d, 10, 0, 0).unwrap()
}

fn item(q: &str, objectives: &[&str], trouble: &[&str], awarded: f64, total: f64) -> AttemptItemInput {
    AttemptItemInput {
        question_ref: Some(q.into()),
        objectives: objectives.iter().map(|s| s.to_string()).collect(),
        trouble_items: trouble.iter().map(|s| s.to_string()).collect(),
        marks_awarded: Some(awarded),
        marks_total: Some(total),
        ..Default::default()
    }
}

fn quiz(
    store: &Store,
    when: DateTime<Utc>,
    items: Vec<AttemptItemInput>,
    cfg: &AnalyticsConfig,
) -> history::AttemptRecorded {
    let input = AttemptInput {
        course_id: "stat-1010".into(),
        kind: "quiz".into(),
        format: Some("mcq".into()),
        channel: Some("chat".into()),
        items,
        scope: vec![],
        started_at: None,
        finished_at: None,
        meta: json!({}),
    };
    history::record_attempt(store, &input, Some("s1"), when, cfg).unwrap()
}

fn setup() -> (tempfile::TempDir, Store, AnalyticsConfig) {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("study-time-memory.md");
    std::fs::copy(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/valid_course.md"),
        &p,
    )
    .unwrap();
    let store = Store::open_in_memory().unwrap();
    index_file(
        &store,
        &p,
        &IndexOptions {
            organise: false,
            keep_backups: 5,
            force: false,
            now: at(11, 1),
        },
    )
    .unwrap();
    let cfg = AnalyticsConfig::default();

    // 1. Nov 10, lesson 1: the two order questions wrong, the two sample space questions right.
    quiz(
        &store,
        at(11, 10),
        vec![
            item("L01.P1", &["O2"], &["T1"], 0.0, 1.0),
            item("L01.P2", &["O1"], &[], 1.0, 1.0),
            item("L01.X1", &["O2"], &["T1"], 0.0, 1.0),
            item("L01.D1", &["O1"], &[], 1.0, 1.0),
        ],
        &cfg,
    );
    // 2. Nov 13, lesson 2 (theory marks): Bayes questions weak.
    quiz(
        &store,
        at(11, 13),
        vec![
            item("L02.P1", &["O1"], &["T1"], 3.0, 3.0),
            item("L02.P2", &["O2"], &["T1"], 2.0, 5.0),
            item("L02.D1", &["O1"], &[], 2.0, 2.0),
            item("L02.D2", &["O2"], &["FG1"], 0.0, 5.0),
        ],
        &cfg,
    );
    // 3. Nov 18, lesson 1.
    quiz(
        &store,
        at(11, 18),
        vec![
            item("L01.P1", &["O2"], &["T1"], 0.0, 1.0),
            item("L01.D2", &["O2"], &["FG1"], 1.0, 1.0),
            item("L01.P2", &["O1"], &[], 1.0, 1.0),
        ],
        &cfg,
    );
    // 4. Nov 25, lesson 2.
    quiz(
        &store,
        at(11, 25),
        vec![
            item("L02.P2", &["O2"], &["T1"], 1.0, 5.0),
            item("L02.D2", &["O2"], &[], 5.0, 5.0),
            item("L02.P1", &["O1"], &["T1"], 3.0, 3.0),
        ],
        &cfg,
    );
    // 5. Nov 30, lesson 1: both order questions right.
    quiz(
        &store,
        at(11, 30),
        vec![
            item("L01.P1", &["O2"], &["T1"], 1.0, 1.0),
            item("X1", &["O2"], &["T1"], 1.0, 1.0),
        ],
        &cfg,
    );
    // Two summaries: Nov 29, Nov 30 and Dec 1.
    for (m, d) in [(11, 29), (11, 30), (12, 1)] {
        let a = ActivityInput {
            course_id: Some("stat-1010".into()),
            kind: "lesson_summary".into(),
            scope: vec!["2".into()],
            meta: json!({}),
            started_at: None,
            finished_at: None,
        };
        history::record_activity(&store, &a, None, at(m, d)).unwrap();
    }
    (dir, store, cfg)
}

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 1, 10, 0, 0).unwrap()
}

#[test]
fn mastery_values() {
    let (_d, store, cfg) = setup();
    let p = analytics::progress(&store, "stat-1010", &[], now(), &cfg).unwrap();
    let get = |l: &str, o: &str| {
        p.lessons
            .iter()
            .find(|x| x.lesson_id == l)
            .unwrap()
            .objectives
            .iter()
            .find(|x| x.objective_id == o)
            .unwrap()
            .clone()
    };
    // L01.O2: scores 0,0 (21 days), 0,1 (13 days), 1,1 (1 day); weights 0.5^(age/14).
    // (0.52521 + 2 x 0.95170) / (2 x 0.35355 + 2 x 0.52521 + 2 x 0.95170) = 0.663
    assert_eq!(get("L01", "O2").mastery, Some(0.663));
    assert_eq!(get("L01", "O2").evidence_n, 6);
    assert_eq!(get("L01", "O1").mastery, Some(1.0));
    // L02.O2: 0.4, 0 (18 days), 0.2, 1.0 (6 days) -> 1.05560 / 2.30624 = 0.458
    assert_eq!(get("L02", "O2").mastery, Some(0.458));
    assert_eq!(get("L02", "O1").mastery, Some(1.0));
    // Lesson 3 has no evidence: not enough data.
    assert!(p
        .lessons
        .iter()
        .find(|x| x.lesson_id == "L03")
        .unwrap()
        .mastery
        .is_none());
}

#[test]
fn weak_point_ranking() {
    let (_d, store, cfg) = setup();
    let w = analytics::weak_points(&store, Some("stat-1010"), &[], 10, now(), &cfg).unwrap();
    let refs: Vec<&str> = w.iter().map(|x| x.target_ref.as_str()).collect();
    // L02.O2: (1 - 0.458) x 1.5 x 0.743 = 0.604
    // L01.T1: missed 3 of its last 5; (1 - 0.4) x 1.0 x 0.952 = 0.571
    // L02.T1: missed 2 of 4; (1 - 0.65) x 1.5 x 0.743 = 0.390
    assert_eq!(refs, vec!["L02.O2", "L01.T1", "L02.T1"]);
    assert_eq!(w[0].rank, 0.604);
    assert_eq!(w[1].rank, 0.571);
    assert_eq!(w[1].recent_misses, Some(3));
    assert_eq!(w[1].item_kind.as_deref(), Some("tricky"));
    assert_eq!(w[2].rank, 0.390);
    assert_eq!(w[0].suggestion, "/quiz-me lesson 2");
    assert_eq!(
        w[0].text.as_deref(),
        Some("Apply Bayes' rule to update a probability")
    );
    let scoped = analytics::weak_points(&store, Some("stat-1010"), &["L01".into()], 10, now(), &cfg).unwrap();
    assert_eq!(scoped.len(), 1);
}

#[test]
fn trend_labels() {
    let (_d, store, cfg) = setup();
    let p = analytics::progress(&store, "stat-1010", &[], now(), &cfg).unwrap();
    let l1 = p.lessons.iter().find(|x| x.lesson_id == "L01").unwrap();
    // L01.O2: last 14 days mean 0.75 against 0 before.
    assert_eq!(
        l1.objectives
            .iter()
            .find(|o| o.objective_id == "O2")
            .unwrap()
            .trend
            .as_deref(),
        Some("improving")
    );
    // L01.O1: only answered in the last 14 days apart from Nov 10 (both 1.0): steady.
    assert_eq!(
        l1.objectives
            .iter()
            .find(|o| o.objective_id == "O1")
            .unwrap()
            .trend
            .as_deref(),
        Some("steady")
    );
    let l2 = p.lessons.iter().find(|x| x.lesson_id == "L02").unwrap();
    // L02.O2: 0.6 against 0.2.
    assert_eq!(
        l2.objectives
            .iter()
            .find(|o| o.objective_id == "O2")
            .unwrap()
            .trend
            .as_deref(),
        Some("improving")
    );
}

#[test]
fn streak_heatmap_totals_and_reviews() {
    let (_d, store, cfg) = setup();
    let s = analytics::streaks(&store, None, now(), &cfg).unwrap();
    // Active Nov 10, 13, 18, 25, 29, 30 and Dec 1.
    assert_eq!((s.current, s.longest, s.active_days), (3, 3, 7));

    let h = analytics::heatmap(&store, None, None, now(), &cfg).unwrap();
    assert_eq!(h.end, "2026-12-01");
    assert_eq!(
        chrono::NaiveDate::parse_from_str(&h.start, "%Y-%m-%d")
            .unwrap()
            .format("%a")
            .to_string(),
        "Sun"
    );
    assert_eq!(h.total, 8);
    assert_eq!(h.thresholds, vec![1, 1, 1]);
    let nov30 = h.days.iter().find(|d| d.date == "2026-11-30").unwrap();
    assert_eq!((nov30.count, nov30.level), (2, 4));
    assert_eq!(nov30.kinds.get("quiz"), Some(&1));
    assert_eq!(h.days.iter().find(|d| d.date == "2026-11-10").unwrap().level, 1);
    assert_eq!(h.days.iter().find(|d| d.date == "2026-11-11").unwrap().level, 0);

    let t = analytics::totals(&store, None).unwrap();
    assert_eq!((t.quizzes, t.questions_answered, t.summaries), (5, 16, 3));

    let due = analytics::due_reviews(&store, Some("stat-1010"), now(), &cfg, 50).unwrap();
    let due_refs: Vec<&str> = due.iter().map(|d| d.target_ref.as_str()).collect();
    assert!(due_refs.contains(&"L02.O2"), "{due_refs:?}");
    assert!(!due_refs.contains(&"L01.O1"), "{due_refs:?}");

    let status = course_status(&store, "stat-1010").unwrap();
    let l2 = status.lessons.iter().find(|l| l.lesson_id == "L02").unwrap();
    assert_eq!(l2.last_practised.as_deref(), Some("2026-11-25T10:00:00Z"));
    assert!(l2.mastery.is_some());
}

#[test]
fn record_attempt_reports_changes_and_warnings() {
    let (_d, store, cfg) = setup();
    let r = quiz(
        &store,
        now(),
        vec![
            item("L02.P2", &["O2"], &["T1"], 5.0, 5.0),
            item("L02.D2", &["O2"], &[], 5.0, 5.0),
            AttemptItemInput {
                question_text: Some("A brand new question".into()),
                lesson_id: Some("2".into()),
                objectives: vec!["O9".into()],
                correct: Some(false),
                ..Default::default()
            },
        ],
        &cfg,
    );
    assert_eq!((r.score, r.max_score, r.n_questions), (10.0, 11.0, 3));
    assert_eq!(r.percent, 90.9);
    assert!(r.warnings.iter().any(|w| w.contains("L02.O9")));
    assert!(
        r.changes.improved.contains(&"L02.O2".to_string())
            || r.changes.resolved.contains(&"L02.O2".to_string())
    );
    let o2 = r.by_objective.iter().find(|o| o.objective == "L02.O2").unwrap();
    assert_eq!(o2.verdict, "secure");
    let hist = history::history(&store, Some("stat-1010"), Some("quiz"), None, 3).unwrap();
    assert_eq!(hist.len(), 3);
    assert_eq!(hist[0].attempt.as_ref().unwrap()["n_questions"], 3);
}
