//! Phase 2 acceptance: store, indexer and full-text search.

use std::path::{Path, PathBuf};

use chrono::{TimeZone, Utc};
use study_time_core::index::{index_file, IndexOptions};
use study_time_core::store::Store;

fn fixture(name: &str) -> String {
    std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name),
    )
    .unwrap()
}

fn opts() -> IndexOptions {
    IndexOptions {
        organise: true,
        keep_backups: 20,
        force: false,
        now: Utc.with_ymd_and_hms(2026, 12, 1, 9, 0, 0).unwrap(),
    }
}

fn count(store: &Store, sql: &str) -> i64 {
    store.conn().query_row(sql, [], |r| r.get(0)).unwrap()
}

fn setup(dir: &Path, name: &str) -> PathBuf {
    let p = dir
        .join("My Courses")
        .join("Study Time")
        .join("study-time-memory.md");
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, fixture(name)).unwrap();
    p
}

#[test]
fn indexing_fills_every_table() {
    let dir = tempfile::tempdir().unwrap();
    let path = setup(dir.path(), "valid_course.md");
    let store = Store::open(&dir.path().join("db").join("study-time.db")).unwrap();
    let out = index_file(&store, &path, &opts()).unwrap();
    assert_eq!(out.course_id, "stat-1010");
    assert!(!out.skipped);
    assert_eq!(out.memory_status, "OK");
    assert_eq!(out.blocks_reindexed, vec!["COURSE", "L01", "L02"]);
    assert_eq!(out.lessons.len(), 3);
    assert_eq!(out.lessons[2].status, "PENDING");

    assert_eq!(count(&store, "SELECT count(*) FROM course"), 1);
    assert_eq!(count(&store, "SELECT count(*) FROM lesson"), 3);
    assert_eq!(
        count(
            &store,
            "SELECT count(*) FROM objective WHERE lesson_id != 'COURSE'"
        ),
        4
    );
    assert_eq!(
        count(
            &store,
            "SELECT count(*) FROM objective WHERE lesson_id = 'COURSE'"
        ),
        2
    );
    assert_eq!(count(&store, "SELECT count(*) FROM question"), 10);
    assert_eq!(count(&store, "SELECT count(*) FROM resource"), 4);
    assert_eq!(count(&store, "SELECT count(*) FROM gap"), 2);
    assert_eq!(count(&store, "SELECT count(*) FROM gap WHERE status = 'OPEN'"), 1);
    assert_eq!(
        count(&store, "SELECT count(*) FROM item WHERE kind = 'tricky'"),
        2
    );
    assert_eq!(
        count(&store, "SELECT count(*) FROM item WHERE kind = 'reference'"),
        2
    );
    assert_eq!(count(&store, "SELECT count(*) FROM memory_block"), 3);
    let lines = fixture("valid_course.md")
        .lines()
        .filter(|l| l.contains(": ") && !l.starts_with("====="))
        .count() as i64;
    assert_eq!(count(&store, "SELECT count(*) FROM memory_line"), lines);
    assert!(count(&store, "SELECT count(*) FROM content_fts") > 20);
    assert_eq!(
        count(
            &store,
            "SELECT count(*) FROM content_fts WHERE content_fts MATCH 'bayes'"
        ),
        count(
            &store,
            "SELECT count(*) FROM content_fts WHERE content_fts MATCH 'Bayes'"
        ),
    );
    let (bank, prio, weight): (i64, String, f64) = store
        .conn()
        .query_row(
            "SELECT bank_size, priority, time_weight FROM lesson WHERE lesson_id = 'L02'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!((bank, prio.as_str(), weight), (5, "HIGH", 1.5));
}

#[test]
fn unchanged_file_is_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let path = setup(dir.path(), "valid_course.md");
    let store = Store::open_in_memory().unwrap();
    index_file(&store, &path, &opts()).unwrap();
    let again = index_file(&store, &path, &opts()).unwrap();
    assert!(again.skipped);
    assert!(again.blocks_reindexed.is_empty());
}

#[test]
fn editing_one_lesson_reindexes_only_it_and_keeps_history() {
    let dir = tempfile::tempdir().unwrap();
    let path = setup(dir.path(), "valid_course.md");
    let store = Store::open_in_memory().unwrap();
    index_file(&store, &path, &opts()).unwrap();
    store
        .conn()
        .execute(
            "INSERT INTO activity (course_id, kind, scope, started_at, finished_at) VALUES ('stat-1010', 'quiz', '[\"L01\"]', '2026-11-30T10:00:00Z', '2026-11-30T10:10:00Z')",
            [],
        )
        .unwrap();

    let edited = fixture("valid_course.md")
        .replace("BLOCK: L01 | REV: 1", "BLOCK: L01 | REV: 2")
        .replace("status: COMPLETE | rev: 1 |", "status: COMPLETE | rev: 2 |")
        .replace("L01.study.time.weight: 1.0", "L01.study.time.weight: 1.4");
    std::fs::write(&path, edited).unwrap();
    let out = index_file(&store, &path, &opts()).unwrap();
    assert_eq!(out.blocks_reindexed, vec!["COURSE", "L01"]);
    assert_eq!(count(&store, "SELECT count(*) FROM activity"), 1);
    assert_eq!(
        count(&store, "SELECT count(*) FROM memory_block WHERE block = 'L01'"),
        2
    );
    let w: f64 = store
        .conn()
        .query_row(
            "SELECT time_weight FROM lesson WHERE lesson_id = 'L01'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(w, 1.4);
}

#[test]
fn damaged_file_is_refused_and_marked() {
    let dir = tempfile::tempdir().unwrap();
    let path = setup(dir.path(), "valid_course.md");
    let store = Store::open_in_memory().unwrap();
    index_file(&store, &path, &opts()).unwrap();
    std::fs::write(&path, fixture("missing_footer.md")).unwrap();
    let e = index_file(&store, &path, &opts()).unwrap_err();
    assert_eq!(e.code, "MEMORY_DAMAGED");
    let st: String = store
        .conn()
        .query_row("SELECT memory_status FROM course", [], |r| r.get(0))
        .unwrap();
    assert_eq!(st, "DAMAGED");
}

#[test]
fn two_courses_with_the_same_code_get_distinct_ids() {
    let dir = tempfile::tempdir().unwrap();
    let a = setup(dir.path(), "valid_course.md");
    let b = dir.path().join("Other").join("study-time-memory.md");
    std::fs::create_dir_all(b.parent().unwrap()).unwrap();
    std::fs::write(&b, fixture("valid_course.md")).unwrap();
    let store = Store::open_in_memory().unwrap();
    let ia = index_file(&store, &a, &opts()).unwrap().course_id;
    let ib = index_file(&store, &b, &opts()).unwrap().course_id;
    assert_eq!(ia, "stat-1010");
    assert!(ib.starts_with("stat-1010-") && ib.len() == "stat-1010-".len() + 6);
    // Stable on re-index.
    assert_eq!(
        index_file(
            &store,
            &b,
            &IndexOptions {
                force: true,
                ..opts()
            }
        )
        .unwrap()
        .course_id,
        ib
    );
}
