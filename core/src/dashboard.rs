//! All the data the dashboard and course progress pages show, gathered in one call.
//! Rendering happens in Python; no numbers are worked out there.

use chrono::{DateTime, Utc};
use serde_json::{json, Value};

use crate::analytics::{self, AnalyticsConfig};
use crate::error::Result;
use crate::history;
use crate::retrieve;
use crate::store::{ts, Store};

pub fn dashboard_data(store: &Store, now: DateTime<Utc>, cfg: &AnalyticsConfig) -> Result<Value> {
    let heat = analytics::heatmap(store, None, None, now, cfg)?;
    let mut by_year = serde_json::Map::new();
    if heat.years.len() > 1 {
        for y in &heat.years {
            by_year.insert(
                y.to_string(),
                serde_json::to_value(analytics::heatmap(store, None, Some(*y), now, cfg)?)?,
            );
        }
    }
    let mut courses = Vec::new();
    for c in retrieve::course_list(store)? {
        let status = match retrieve::course_status(store, &c.course_id) {
            Ok(s) => serde_json::to_value(s)?,
            Err(_) => {
                json!({ "course": c, "lessons": [], "open_gaps": [], "resources": [], "top_difficulties": [] })
            }
        };
        let prog = analytics::progress(store, &c.course_id, &[], now, cfg).ok();
        let tot = analytics::totals(store, Some(&c.course_id))?;
        courses.push(json!({
            "course_id": c.course_id,
            "summary": c,
            "status": status,
            "mastery": prog.as_ref().and_then(|p| p.mastery),
            "trend": prog.as_ref().and_then(|p| p.trend.clone()),
            "progress": prog,
            "totals": tot,
        }));
    }
    Ok(json!({
        "generated_at": ts(now),
        "tz_offset_minutes": cfg.tz_offset_minutes,
        "totals": analytics::totals(store, None)?,
        "streaks": analytics::streaks(store, None, now, cfg)?,
        "heatmap": heat,
        "heatmaps_by_year": by_year,
        "courses": courses,
        "feed": history::history(store, None, None, None, 300)?,
        "scores": analytics::score_series(store, None)?,
        "weak_points": analytics::weak_points(store, None, &[], 15, now, cfg)?,
        "due": analytics::due_reviews(store, None, now, cfg, 30)?,
        "config": cfg,
    }))
}
