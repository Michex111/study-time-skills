//! One course per chat session.
//!
//! Each chat (one MCP server process, or an explicit session ID) is bound to the first
//! course it uses. A call for a different course is refused with a hint to start a new
//! chat, so one chat's context never fills up with two courses' material.
//! The session also remembers what memory content it has already sent (delta reads).

use chrono::{DateTime, Utc};
use rusqlite::{params, OptionalExtension};
use serde::Serialize;

use crate::error::{CoreError, Result};
use crate::store::{ts, Store};

#[derive(Debug, Clone, Serialize)]
pub struct SessionInfo {
    pub session_id: String,
    pub course_id: Option<String>,
    pub course_title: Option<String>,
    pub started_at: String,
    pub last_seen_at: String,
    pub served_tokens: i64,
    /// Tokens not re-sent thanks to delta reads.
    pub saved_tokens: i64,
    pub parts_served: i64,
}

/// Create the session row if needed and update its last-seen time.
pub fn touch(store: &Store, session_id: &str, client: Option<&str>, now: DateTime<Utc>) -> Result<()> {
    let n = ts(now);
    store.conn().execute(
        "INSERT INTO chat_session (session_id, client, started_at, last_seen_at) VALUES (?1, ?2, ?3, ?3)
         ON CONFLICT(session_id) DO UPDATE SET last_seen_at = excluded.last_seen_at",
        params![session_id, client, n],
    )?;
    Ok(())
}

pub fn info(store: &Store, session_id: &str) -> Result<Option<SessionInfo>> {
    let conn = store.conn();
    let row = conn
        .query_row(
            "SELECT s.session_id, s.course_id, c.title, s.started_at, s.last_seen_at, s.served_tokens, s.saved_tokens,
                    (SELECT count(*) FROM session_served WHERE session_id = s.session_id)
             FROM chat_session s LEFT JOIN course c ON c.course_id = s.course_id WHERE s.session_id = ?1",
            [session_id],
            |r| {
                Ok(SessionInfo {
                    session_id: r.get(0)?,
                    course_id: r.get(1)?,
                    course_title: r.get(2)?,
                    started_at: r.get(3)?,
                    last_seen_at: r.get(4)?,
                    served_tokens: r.get(5)?,
                    saved_tokens: r.get(6)?,
                    parts_served: r.get(7)?,
                })
            },
        )
        .optional()?;
    Ok(row)
}

/// Bind the session to `course_id` if it is not bound yet, or check it is the same course.
///
/// With `enforce` false (the owner turned the rule off in config) any course is accepted
/// and the binding follows the latest course used.
pub fn check_course(
    store: &Store,
    session_id: &str,
    course_id: &str,
    enforce: bool,
    now: DateTime<Utc>,
) -> Result<SessionInfo> {
    touch(store, session_id, None, now)?;
    let conn = store.conn();
    let exists: bool = conn
        .query_row("SELECT 1 FROM course WHERE course_id = ?1", [course_id], |_| {
            Ok(())
        })
        .optional()?
        .is_some();
    if !exists {
        return Err(CoreError::not_found(
            format!("no indexed course with id `{course_id}`"),
            "Call course_list to see the course IDs, or memory_index on the course's study-time-memory.md first.",
        ));
    }
    let bound: Option<String> = conn.query_row(
        "SELECT course_id FROM chat_session WHERE session_id = ?1",
        [session_id],
        |r| r.get(0),
    )?;
    match bound {
        Some(b) if b != course_id && enforce => {
            let title = |id: &str| -> String {
                conn.query_row("SELECT title FROM course WHERE course_id = ?1", [id], |r| {
                    r.get::<_, String>(0)
                })
                .unwrap_or_else(|_| id.to_string())
            };
            return Err(CoreError::new(
                "SESSION_COURSE_MISMATCH",
                format!(
                    "this chat is for {} ({b}); {} ({course_id}) needs its own chat",
                    title(&b),
                    title(course_id)
                ),
                "Tell the user: one course per chat keeps each chat's context small and focused. Start a new chat for the other course and ask there.",
            )
            .with_details(serde_json::json!({ "bound_course": b, "requested_course": course_id })));
        }
        Some(b) if b == course_id => {}
        _ => {
            conn.execute(
                "UPDATE chat_session SET course_id = ?2 WHERE session_id = ?1",
                params![session_id, course_id],
            )?;
            // A different course invalidates what was served before.
            conn.execute("DELETE FROM session_served WHERE session_id = ?1", [session_id])?;
        }
    }
    info(store, session_id)?
        .ok_or_else(|| CoreError::new("SESSION_ERROR", "session vanished", "Retry the call."))
}

/// Has this exact content (`hash`) of `part_key` already been sent in this session?
pub fn was_served(store: &Store, session_id: &str, part_key: &str, hash: &str) -> Result<bool> {
    Ok(store
        .conn()
        .query_row(
            "SELECT 1 FROM session_served WHERE session_id = ?1 AND part_key = ?2 AND hash = ?3",
            params![session_id, part_key, hash],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

pub fn mark_served(
    store: &Store,
    session_id: &str,
    part_key: &str,
    hash: &str,
    tokens: usize,
    now: DateTime<Utc>,
) -> Result<()> {
    store.conn().execute(
        "INSERT OR REPLACE INTO session_served (session_id, part_key, hash, tokens, served_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![session_id, part_key, hash, tokens as i64, ts(now)],
    )?;
    Ok(())
}

pub fn add_tokens(store: &Store, session_id: &str, served: usize, saved: usize) -> Result<()> {
    store.conn().execute(
        "UPDATE chat_session SET served_tokens = served_tokens + ?2, saved_tokens = saved_tokens + ?3 WHERE session_id = ?1",
        params![session_id, served as i64, saved as i64],
    )?;
    Ok(())
}

/// Forget what was served (after the chat was compacted, the model no longer has it).
pub fn forget_served(store: &Store, session_id: &str) -> Result<usize> {
    Ok(store
        .conn()
        .execute("DELETE FROM session_served WHERE session_id = ?1", [session_id])?)
}
