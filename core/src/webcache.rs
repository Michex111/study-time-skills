//! Cache of web pages fetched for research, so the same page is never fetched (or paid
//! for in tokens) twice. Fetching and text extraction happen in Python; storage is here.

use chrono::{DateTime, Utc};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::Result;
use crate::fsutil::sha256_hex;
use crate::store::{parse_ts, ts, Store};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Entry {
    pub url: String,
    #[serde(default)]
    pub final_url: Option<String>,
    #[serde(default)]
    pub status: Option<i64>,
    #[serde(default)]
    pub content_type: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub site: Option<String>,
    pub text: String,
    #[serde(default)]
    pub meta: Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct Cached {
    #[serde(flatten)]
    pub entry: Entry,
    pub fetched_at: String,
    pub age_days: f64,
    pub text_hash: String,
}

pub fn get(store: &Store, url: &str, max_age_days: f64, now: DateTime<Utc>) -> Result<Option<Cached>> {
    let row = store
        .conn()
        .query_row(
            "SELECT url, final_url, status, content_type, title, site, text, meta, fetched_at, text_hash FROM web_cache WHERE url = ?1",
            [url],
            |r| {
                Ok((
                    Entry {
                        url: r.get(0)?,
                        final_url: r.get(1)?,
                        status: r.get(2)?,
                        content_type: r.get(3)?,
                        title: r.get(4)?,
                        site: r.get(5)?,
                        text: r.get(6)?,
                        meta: serde_json::from_str(&r.get::<_, String>(7)?).unwrap_or(Value::Null),
                    },
                    r.get::<_, String>(8)?,
                    r.get::<_, String>(9)?,
                ))
            },
        )
        .optional()?;
    Ok(row.and_then(|(entry, fetched_at, text_hash)| {
        let age = parse_ts(&fetched_at)
            .map(|t| (now - t).num_seconds() as f64 / 86_400.0)
            .unwrap_or(f64::MAX);
        (age <= max_age_days).then_some(Cached {
            entry,
            fetched_at,
            age_days: (age * 10.0).round() / 10.0,
            text_hash,
        })
    }))
}

pub fn put(store: &Store, entry: &Entry, now: DateTime<Utc>) -> Result<Cached> {
    let hash = sha256_hex(entry.text.as_bytes());
    let meta = if entry.meta.is_null() {
        "{}".to_string()
    } else {
        entry.meta.to_string()
    };
    store.conn().execute(
        "INSERT OR REPLACE INTO web_cache (url, final_url, fetched_at, status, content_type, title, site, text, text_hash, meta)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![entry.url, entry.final_url, ts(now), entry.status, entry.content_type, entry.title, entry.site, entry.text, hash, meta],
    )?;
    Ok(Cached {
        entry: entry.clone(),
        fetched_at: ts(now),
        age_days: 0.0,
        text_hash: hash,
    })
}
