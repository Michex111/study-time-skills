//! study_time._core: a thin PyO3 layer over study-time-core.
//!
//! Every function returns JSON text (the Python wrapper in `study_time/core.py` turns it
//! into dicts and lists) and raises `CoreError(code, message, hint, details_json)` on error.
//! There is no business logic here.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use chrono::{DateTime, Utc};
use pyo3::create_exception;
use pyo3::exceptions::PyException;
use pyo3::prelude::*;
use serde::Serialize;
use study_time_core::analytics::{self, AnalyticsConfig};
use study_time_core::history::{self, ActivityInput, AttemptInput};
use study_time_core::index::{index_file, IndexOptions};
use study_time_core::memory::organise::{organise_file, organise_text};
use study_time_core::memory::parse::parse;
use study_time_core::memory::split::split_file;
use study_time_core::memory::update::{patch_block_file, write_blocks_file, UpdateOptions};
use study_time_core::memory::validate::{validate, RULES};
use study_time_core::store::Store;
use study_time_core::{dashboard, fsutil, retrieve, session, CoreError};

create_exception!(_core, StudyTimeError, PyException);

fn err(e: CoreError) -> PyErr {
    let details = e.details.as_ref().map(|d| d.to_string()).unwrap_or_default();
    StudyTimeError::new_err((e.code.to_string(), e.message, e.hint, details))
}

fn out<T: Serialize>(r: study_time_core::Result<T>) -> PyResult<String> {
    let v = r.map_err(err)?;
    serde_json::to_string(&v).map_err(|e| err(e.into()))
}

fn parse_now(now: Option<&str>) -> PyResult<DateTime<Utc>> {
    match now {
        None => Ok(Utc::now()),
        Some(s) => study_time_core::store::parse_ts(s)
            .ok_or_else(|| err(CoreError::invalid_input(format!("`{s}` is not an RFC 3339 time")))),
    }
}

fn cfg(json: Option<&str>) -> PyResult<AnalyticsConfig> {
    match json {
        None => Ok(AnalyticsConfig::default()),
        Some(s) => serde_json::from_str(s).map_err(|e| err(e.into())),
    }
}

fn from_json<T: serde::de::DeserializeOwned>(s: &str) -> PyResult<T> {
    serde_json::from_str(s).map_err(|e| err(CoreError::invalid_input(e.to_string())))
}

// ---------------- memory files (no database) ----------------

#[pyfunction]
fn validate_text(text: &str) -> PyResult<String> {
    out(Ok(validate(&parse(text))))
}

#[pyfunction]
fn validate_file(path: PathBuf) -> PyResult<String> {
    out(fsutil::read_text(&path).map(|t| validate(&parse(&t))))
}

#[pyfunction]
fn organise_preview(text: &str) -> PyResult<String> {
    out(organise_text(text).map(|(o, r)| serde_json::json!({ "organised": o, "report": r })))
}

#[pyfunction]
#[pyo3(signature = (path, keep_backups = 20))]
fn organise(path: PathBuf, keep_backups: usize) -> PyResult<String> {
    out(organise_file(&path, keep_backups))
}

#[pyfunction]
#[pyo3(signature = (path, out_dir, keep_backups = 20))]
fn split(path: PathBuf, out_dir: PathBuf, keep_backups: usize) -> PyResult<String> {
    out(split_file(&path, &out_dir, keep_backups).map(|parts| {
        parts
            .into_iter()
            .map(|(p, path)| serde_json::json!({ "title": p.title, "slug": p.slug, "blocks": p.blocks, "path": path }))
            .collect::<Vec<_>>()
    }))
}

fn update_opts(
    sync_index: bool,
    today: Option<&str>,
    reason: Option<String>,
    allow_errors: bool,
) -> UpdateOptions {
    UpdateOptions {
        sync_index,
        today: today
            .map(String::from)
            .unwrap_or_else(|| Utc::now().format("%Y-%m-%d").to_string()),
        reason,
        allow_errors,
    }
}

#[pyfunction]
#[pyo3(signature = (path, blocks, sync_index = true, today = None, reason = None, allow_errors = false, keep_backups = 20))]
fn write_blocks(
    path: PathBuf,
    blocks: &str,
    sync_index: bool,
    today: Option<&str>,
    reason: Option<String>,
    allow_errors: bool,
    keep_backups: usize,
) -> PyResult<String> {
    out(write_blocks_file(
        &path,
        blocks,
        &update_opts(sync_index, today, reason, allow_errors),
        keep_backups,
    ))
}

#[pyfunction]
#[pyo3(signature = (path, block, set_json, remove, sync_index = true, today = None, reason = None, allow_errors = false, keep_backups = 20))]
#[allow(clippy::too_many_arguments)]
fn patch_block(
    path: PathBuf,
    block: &str,
    set_json: &str,
    remove: Vec<String>,
    sync_index: bool,
    today: Option<&str>,
    reason: Option<String>,
    allow_errors: bool,
    keep_backups: usize,
) -> PyResult<String> {
    let set: Vec<(String, String)> = from_json(set_json)?;
    out(patch_block_file(
        &path,
        block,
        &set,
        &remove,
        &update_opts(sync_index, today, reason, allow_errors),
        keep_backups,
    ))
}

#[pyfunction]
fn rules() -> PyResult<String> {
    let v: Vec<_> = RULES
        .iter()
        .map(|r| serde_json::json!({ "id": r.id, "severity": format!("{:?}", r.severity).to_uppercase(), "structural": r.structural, "summary": r.summary }))
        .collect();
    out(Ok(v))
}

#[pyfunction]
fn sha256(data: &[u8]) -> String {
    fsutil::sha256_hex(data)
}

#[pyfunction]
fn abs_path(path: PathBuf) -> String {
    fsutil::abs_path(&path).to_string_lossy().into_owned()
}

#[pyfunction]
fn estimate_tokens(text: &str) -> usize {
    study_time_core::util::estimate_tokens(text)
}

// ---------------- the database ----------------

#[pyclass(module = "study_time._core")]
struct Core {
    store: Mutex<Store>,
    path: String,
}

impl Core {
    fn with<T>(&self, f: impl FnOnce(&Store) -> study_time_core::Result<T>) -> study_time_core::Result<T> {
        let guard = self
            .store
            .lock()
            .map_err(|_| CoreError::new("LOCK", "database lock poisoned", "Restart the server."))?;
        f(&guard)
    }
}

#[pymethods]
impl Core {
    #[new]
    fn new(db_path: &str) -> PyResult<Self> {
        let store = if db_path == ":memory:" {
            Store::open_in_memory()
        } else {
            Store::open(Path::new(db_path))
        }
        .map_err(err)?;
        Ok(Core {
            store: Mutex::new(store),
            path: db_path.to_string(),
        })
    }

    #[getter]
    fn db_path(&self) -> String {
        self.path.clone()
    }

    fn schema_version(&self) -> PyResult<i64> {
        self.with(|s| s.schema_version()).map_err(err)
    }

    #[pyo3(signature = (path, organise = true, force = false, keep_backups = 20, now = None))]
    fn index(
        &self,
        py: Python<'_>,
        path: PathBuf,
        organise: bool,
        force: bool,
        keep_backups: usize,
        now: Option<&str>,
    ) -> PyResult<String> {
        let now = parse_now(now)?;
        py.detach(|| {
            out(self.with(|s| {
                index_file(
                    s,
                    &path,
                    &IndexOptions {
                        organise,
                        keep_backups,
                        force,
                        now,
                    },
                )
            }))
        })
    }

    #[pyo3(signature = (request_json, session_id = None, now = None))]
    fn get(&self, request_json: &str, session_id: Option<&str>, now: Option<&str>) -> PyResult<String> {
        let req: retrieve::GetRequest = from_json(request_json)?;
        let now = parse_now(now)?;
        out(self.with(|s| retrieve::get(s, &req, session_id, now)))
    }

    fn outline(&self, course_id: &str) -> PyResult<String> {
        out(self.with(|s| retrieve::outline(s, course_id)))
    }

    #[pyo3(signature = (course_id, query, kinds = vec![], limit = 10))]
    fn search(&self, course_id: &str, query: &str, kinds: Vec<String>, limit: usize) -> PyResult<String> {
        out(self.with(|s| retrieve::search(s, course_id, query, &kinds, limit)))
    }

    fn course_list(&self) -> PyResult<String> {
        out(self.with(retrieve::course_list))
    }

    #[pyo3(signature = (course_id, scope = vec![]))]
    fn card_sources(&self, course_id: &str, scope: Vec<String>) -> PyResult<String> {
        out(self.with(|s| retrieve::card_sources(s, course_id, &scope)))
    }

    fn course_status(&self, course_id: &str) -> PyResult<String> {
        out(self.with(|s| retrieve::course_status(s, course_id)))
    }

    fn course_for_path(&self, path: PathBuf) -> PyResult<String> {
        let abs = fsutil::abs_path(&path).to_string_lossy().into_owned();
        out(self.with(|s| retrieve::course_for_path(s, &abs)))
    }

    // ---- sessions ----

    #[pyo3(signature = (session_id, client = None, now = None))]
    fn session_touch(&self, session_id: &str, client: Option<&str>, now: Option<&str>) -> PyResult<()> {
        let now = parse_now(now)?;
        self.with(|s| session::touch(s, session_id, client, now))
            .map_err(err)
    }

    #[pyo3(signature = (session_id, course_id, enforce = true, now = None))]
    fn session_check(
        &self,
        session_id: &str,
        course_id: &str,
        enforce: bool,
        now: Option<&str>,
    ) -> PyResult<String> {
        let now = parse_now(now)?;
        out(self.with(|s| session::check_course(s, session_id, course_id, enforce, now)))
    }

    fn session_info(&self, session_id: &str) -> PyResult<String> {
        out(self.with(|s| session::info(s, session_id)))
    }

    fn session_forget(&self, session_id: &str) -> PyResult<usize> {
        self.with(|s| session::forget_served(s, session_id)).map_err(err)
    }

    // ---- history and analytics ----

    #[pyo3(signature = (input_json, session_id = None, now = None))]
    fn record_activity(
        &self,
        input_json: &str,
        session_id: Option<&str>,
        now: Option<&str>,
    ) -> PyResult<String> {
        let input: ActivityInput = from_json(input_json)?;
        let now = parse_now(now)?;
        out(self.with(|s| history::record_activity(s, &input, session_id, now)))
    }

    #[pyo3(signature = (input_json, session_id = None, now = None, config_json = None))]
    fn record_attempt(
        &self,
        input_json: &str,
        session_id: Option<&str>,
        now: Option<&str>,
        config_json: Option<&str>,
    ) -> PyResult<String> {
        let input: AttemptInput = from_json(input_json)?;
        let now = parse_now(now)?;
        let c = cfg(config_json)?;
        out(self.with(|s| history::record_attempt(s, &input, session_id, now, &c)))
    }

    #[pyo3(signature = (course_id = None, scope = vec![], limit = 10, now = None, config_json = None))]
    fn weak_points(
        &self,
        course_id: Option<&str>,
        scope: Vec<String>,
        limit: usize,
        now: Option<&str>,
        config_json: Option<&str>,
    ) -> PyResult<String> {
        let now = parse_now(now)?;
        let c = cfg(config_json)?;
        out(self.with(|s| analytics::weak_points(s, course_id, &scope, limit, now, &c)))
    }

    #[pyo3(signature = (course_id = None, kind = None, since = None, limit = 50))]
    fn history(
        &self,
        course_id: Option<&str>,
        kind: Option<&str>,
        since: Option<&str>,
        limit: usize,
    ) -> PyResult<String> {
        out(self.with(|s| history::history(s, course_id, kind, since, limit)))
    }

    #[pyo3(signature = (course_id, scope = vec![], now = None, config_json = None))]
    fn progress(
        &self,
        course_id: &str,
        scope: Vec<String>,
        now: Option<&str>,
        config_json: Option<&str>,
    ) -> PyResult<String> {
        let now = parse_now(now)?;
        let c = cfg(config_json)?;
        out(self.with(|s| analytics::progress(s, course_id, &scope, now, &c)))
    }

    #[pyo3(signature = (course_id = None, limit = 30, now = None, config_json = None))]
    fn due_reviews(
        &self,
        course_id: Option<&str>,
        limit: usize,
        now: Option<&str>,
        config_json: Option<&str>,
    ) -> PyResult<String> {
        let now = parse_now(now)?;
        let c = cfg(config_json)?;
        out(self.with(|s| analytics::due_reviews(s, course_id, now, &c, limit)))
    }

    #[pyo3(signature = (course_id = None, now = None, config_json = None))]
    fn streaks(
        &self,
        course_id: Option<&str>,
        now: Option<&str>,
        config_json: Option<&str>,
    ) -> PyResult<String> {
        let now = parse_now(now)?;
        let c = cfg(config_json)?;
        out(self.with(|s| analytics::streaks(s, course_id, now, &c)))
    }

    #[pyo3(signature = (now = None, config_json = None))]
    fn dashboard_data(&self, now: Option<&str>, config_json: Option<&str>) -> PyResult<String> {
        let now = parse_now(now)?;
        let c = cfg(config_json)?;
        out(self.with(|s| dashboard::dashboard_data(s, now, &c)))
    }

    // ---- web cache ----

    #[pyo3(signature = (url, max_age_days = 30.0, now = None))]
    fn web_cache_get(&self, url: &str, max_age_days: f64, now: Option<&str>) -> PyResult<String> {
        let now = parse_now(now)?;
        out(self.with(|s| study_time_core::webcache::get(s, url, max_age_days, now)))
    }

    #[pyo3(signature = (entry_json, now = None))]
    fn web_cache_put(&self, entry_json: &str, now: Option<&str>) -> PyResult<String> {
        let entry: study_time_core::webcache::Entry = from_json(entry_json)?;
        let now = parse_now(now)?;
        out(self.with(|s| study_time_core::webcache::put(s, &entry, now)))
    }
}

#[pymodule]
fn _core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("StudyTimeError", m.py().get_type::<StudyTimeError>())?;
    m.add_class::<Core>()?;
    for f in [
        wrap_pyfunction!(validate_text, m)?,
        wrap_pyfunction!(validate_file, m)?,
        wrap_pyfunction!(organise_preview, m)?,
        wrap_pyfunction!(organise, m)?,
        wrap_pyfunction!(split, m)?,
        wrap_pyfunction!(write_blocks, m)?,
        wrap_pyfunction!(patch_block, m)?,
        wrap_pyfunction!(rules, m)?,
        wrap_pyfunction!(sha256, m)?,
        wrap_pyfunction!(abs_path, m)?,
        wrap_pyfunction!(estimate_tokens, m)?,
    ] {
        m.add_function(f)?;
    }
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
