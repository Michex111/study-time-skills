//! study-time-core: the low-level engine behind the Study Time tools.
//!
//! * [`memory`]: parse, validate, organise, split and update `study-time-memory.md` files;
//! * [`store`]: the SQLite database and its migrations;
//! * [`index`]: copy a memory file into the content tables and full-text search;
//! * [`retrieve`]: token-efficient reads of indexed memory;
//! * [`history`]: record activity and quiz or test attempts;
//! * [`analytics`]: mastery, weak points, trends, streaks, heatmap and reviews;
//! * [`session`]: one course per chat session.

pub mod analytics;
pub mod dashboard;
pub mod error;
pub mod fsutil;
pub mod history;
pub mod index;
pub mod memory;
pub mod retrieve;
pub mod session;
pub mod store;
pub mod util;
pub mod webcache;

pub use error::{CoreError, Result};
