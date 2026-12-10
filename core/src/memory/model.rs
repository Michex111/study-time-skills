//! Typed views over parsed blocks.
//!
//! The raw lines are always kept (see [`RawBlock`]), so keys this version does not know
//! about survive every read and rewrite. The typed views only add structure on top.

use std::collections::BTreeMap;

use serde::Serialize;

use super::parse::{Parsed, RawBlock};

/// Item groups inside a lesson block: `Lnn.<group>.<ID>`.
pub const ITEM_GROUPS: &[&str] = &[
    "objective",
    "concept",
    "definition",
    "formula",
    "method",
    "example",
    "emphasis",
    "question",
    "difficult",
    "tricky",
    "forgettable",
    "gap",
    "supplement",
    "reference",
];

/// The groups stored in the `item` table (schema kinds).
pub const CONTENT_KINDS: &[&str] = &[
    "concept",
    "definition",
    "formula",
    "method",
    "example",
    "emphasis",
    "difficult",
    "tricky",
    "forgettable",
    "supplement",
];

pub const TROUBLE_KINDS: &[&str] = &["difficult", "tricky", "forgettable"];

/// Words that start a labelled part inside a ` :: ` separated value, e.g. `source: R01 slide 5`.
const INLINE_FIELD_WORDS: &[&str] = &[
    "source",
    "use when",
    "hook",
    "fix",
    "avoid",
    "signal",
    "evidence",
    "closes",
    "status",
    "working",
    "url",
    "objectives",
    "shows",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum BlockKind {
    Course,
    Lesson(u32),
    Unknown,
}

/// `COURSE` is the course block, `L` followed by digits is a lesson block.
pub fn block_kind(name: &str) -> BlockKind {
    if name == "COURSE" {
        return BlockKind::Course;
    }
    match lesson_number(name) {
        Some(n) => BlockKind::Lesson(n),
        None => BlockKind::Unknown,
    }
}

pub fn lesson_number(name: &str) -> Option<u32> {
    let digits = name.strip_prefix('L')?;
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// A value split into its head parts (` :: `) and labelled fields (` | `).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SplitValue {
    pub head: Vec<String>,
    pub fields: Vec<(String, String)>,
}

impl SplitValue {
    pub fn field(&self, name: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
    pub fn head_text(&self) -> String {
        self.head.join(" :: ")
    }
}

fn split_labelled(part: &str, allowed: Option<&[&str]>) -> Option<(String, String)> {
    let (k, v) = part.split_once(": ")?;
    let k = k.trim();
    let ok = match allowed {
        Some(words) => words.contains(&k),
        None => {
            !k.is_empty()
                && k.len() <= 24
                && k.chars().all(|c| c.is_ascii_alphanumeric() || " ._-".contains(c))
        }
    };
    ok.then(|| (k.to_string(), v.trim().to_string()))
}

/// Split a value: segments on ` | `, the first segment's parts on ` :: `.
///
/// When `head_is_field` is true the first segment is itself `key: value`
/// (as in `lesson.index` and `resource` lines).
pub fn split_value(value: &str, head_is_field: bool) -> SplitValue {
    let mut out = SplitValue::default();
    for (i, seg) in value.split(" | ").enumerate() {
        if i == 0 && !head_is_field {
            for part in seg.split(" :: ") {
                match split_labelled(part, Some(INLINE_FIELD_WORDS)) {
                    Some(kv) if !out.head.is_empty() => out.fields.push(kv),
                    _ => out.head.push(part.trim().to_string()),
                }
            }
            continue;
        }
        match split_labelled(seg, None) {
            Some((k, v)) => {
                // `source: R01 :: closes: G1` style chains after a pipe field.
                let mut parts = v.split(" :: ");
                let first = parts.next().unwrap_or("").to_string();
                out.fields.push((k, first));
                for p in parts {
                    match split_labelled(p, Some(INLINE_FIELD_WORDS)) {
                        Some(kv) => out.fields.push(kv),
                        None => {
                            if let Some(last) = out.fields.last_mut() {
                                last.1.push_str(" :: ");
                                last.1.push_str(p);
                            }
                        }
                    }
                }
            }
            None => {
                // Not labelled: it belongs to the text before it.
                if let Some(last) = out.fields.last_mut() {
                    last.1.push_str(" | ");
                    last.1.push_str(seg);
                } else if let Some(h) = out.head.last_mut() {
                    h.push_str(" | ");
                    h.push_str(seg);
                } else {
                    out.head.push(seg.to_string());
                }
            }
        }
    }
    out
}

/// What a key inside a lesson block refers to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum LessonKey {
    Item { group: String, id: String },
    Scalar(String),
}

/// Classify `L05.question.P1` (item) or `L05.score.coverage` (scalar). `None` if the prefix is wrong.
pub fn classify_lesson_key(lesson: &str, key: &str) -> Option<LessonKey> {
    let rest = key.strip_prefix(lesson)?.strip_prefix('.')?;
    if let Some((group, id)) = rest.split_once('.') {
        if ITEM_GROUPS.contains(&group) && !id.contains('.') && !id.is_empty() {
            return Some(LessonKey::Item {
                group: group.to_string(),
                id: id.to_string(),
            });
        }
    }
    Some(LessonKey::Scalar(rest.to_string()))
}

#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub lesson: String,
    pub group: String,
    pub id: String,
    pub value: String,
    pub split: SplitValue,
    pub line_no: usize,
}

impl Item {
    pub fn full_id(&self) -> String {
        format!("{}.{}", self.lesson, self.id)
    }
    pub fn field(&self, name: &str) -> Option<&str> {
        self.split.field(name)
    }
    /// The title: the first head part.
    pub fn title(&self) -> &str {
        self.split.head.first().map(String::as_str).unwrap_or("")
    }
    /// Everything after the title in the head.
    pub fn body(&self) -> String {
        self.split
            .head
            .iter()
            .skip(1)
            .cloned()
            .collect::<Vec<_>>()
            .join(" :: ")
    }
    /// For a question, the origin letter: P, X or D.
    pub fn origin(&self) -> &str {
        self.id.get(..1).unwrap_or("")
    }
    /// A comma or space separated list field, e.g. `objectives: O1, O2`.
    pub fn list_field(&self, name: &str) -> Vec<String> {
        parse_id_list(self.field(name).unwrap_or(""))
    }
}

/// `O1, O2` or `O1 O2` or `none` into IDs.
pub fn parse_id_list(s: &str) -> Vec<String> {
    s.split([',', ' ', ';'])
        .map(|x| x.trim())
        .filter(|x| !x.is_empty() && !matches!(*x, "none" | "not" | "stated" | "found" | "and"))
        .map(String::from)
        .collect()
}

#[derive(Debug, Clone, Serialize)]
pub struct LessonView {
    pub id: String,
    pub number: u32,
    pub rev: u32,
    pub items: Vec<Item>,
    pub scalars: BTreeMap<String, String>,
}

impl LessonView {
    pub fn from_block(b: &RawBlock) -> Option<Self> {
        let number = lesson_number(&b.name)?;
        let mut items = Vec::new();
        let mut scalars = BTreeMap::new();
        for l in &b.lines {
            match classify_lesson_key(&b.name, &l.key) {
                Some(LessonKey::Item { group, id }) => items.push(Item {
                    lesson: b.name.clone(),
                    split: split_value(&l.value, false),
                    group,
                    id,
                    value: l.value.clone(),
                    line_no: l.line_no,
                }),
                Some(LessonKey::Scalar(name)) => {
                    scalars.entry(name).or_insert_with(|| l.value.clone());
                }
                None => {}
            }
        }
        Some(Self {
            id: b.name.clone(),
            number,
            rev: b.rev.unwrap_or(0),
            items,
            scalars,
        })
    }

    pub fn scalar(&self, name: &str) -> Option<&str> {
        self.scalars.get(name).map(String::as_str)
    }
    pub fn items_of<'a>(&'a self, group: &'a str) -> impl Iterator<Item = &'a Item> + 'a {
        self.items.iter().filter(move |i| i.group == group)
    }
    pub fn item(&self, id: &str) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }
    pub fn status(&self) -> &str {
        self.scalar("status").unwrap_or("")
    }
    pub fn title(&self) -> &str {
        self.scalar("title").unwrap_or("")
    }
    pub fn question_count(&self) -> usize {
        self.items_of("question").count()
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct IndexEntry {
    pub lesson_id: String,
    pub split: SplitValue,
    pub line_no: usize,
}

impl IndexEntry {
    pub fn field(&self, name: &str) -> Option<&str> {
        self.split.field(name)
    }
    pub fn rev(&self) -> Option<u32> {
        self.field("rev").and_then(|r| r.trim().parse().ok())
    }
    pub fn bank(&self) -> Option<u32> {
        self.field("bank").and_then(|r| r.trim().parse().ok())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CourseView {
    pub rev: u32,
    pub scalars: BTreeMap<String, String>,
    pub index: Vec<IndexEntry>,
    /// `resource.Rnn` lines: (id, split value, line number).
    pub resources: Vec<(String, SplitValue, usize)>,
    /// Lines grouped by prefix, e.g. `course.objective` -> [(CO1, value)].
    pub lists: BTreeMap<String, Vec<(String, String, usize)>>,
}

const COURSE_LISTS: &[&str] = &[
    "course.objective",
    "course.difficulty.top",
    "course.gap.open",
    "course.reference",
];

impl CourseView {
    pub fn from_block(b: &RawBlock) -> Self {
        let mut v = CourseView {
            rev: b.rev.unwrap_or(0),
            scalars: BTreeMap::new(),
            index: Vec::new(),
            resources: Vec::new(),
            lists: BTreeMap::new(),
        };
        'lines: for l in &b.lines {
            if let Some(id) = l.key.strip_prefix("lesson.index.") {
                v.index.push(IndexEntry {
                    lesson_id: id.to_string(),
                    split: split_value(&l.value, true),
                    line_no: l.line_no,
                });
                continue;
            }
            if let Some(id) = l.key.strip_prefix("resource.") {
                v.resources
                    .push((id.to_string(), split_value(&l.value, true), l.line_no));
                continue;
            }
            for prefix in COURSE_LISTS {
                if let Some(id) = l.key.strip_prefix(prefix).and_then(|r| r.strip_prefix('.')) {
                    v.lists.entry(prefix.to_string()).or_default().push((
                        id.to_string(),
                        l.value.clone(),
                        l.line_no,
                    ));
                    continue 'lines;
                }
            }
            v.scalars.entry(l.key.clone()).or_insert_with(|| l.value.clone());
        }
        v
    }

    pub fn scalar(&self, key: &str) -> Option<&str> {
        self.scalars.get(key).map(String::as_str)
    }
    pub fn list(&self, prefix: &str) -> &[(String, String, usize)] {
        self.lists.get(prefix).map(Vec::as_slice).unwrap_or(&[])
    }
    pub fn index_entry(&self, lesson: &str) -> Option<&IndexEntry> {
        self.index.iter().find(|e| e.lesson_id == lesson)
    }
}

/// The current memory: the highest REV of every block, plus typed views.
#[derive(Debug, Clone, Serialize)]
pub struct Memory {
    /// Current blocks in canonical order: COURSE, lessons by number, then anything else by name.
    pub blocks: Vec<RawBlock>,
    pub course: Option<CourseView>,
    pub lessons: Vec<LessonView>,
}

fn order_key(name: &str) -> (u8, u32, String) {
    match block_kind(name) {
        BlockKind::Course => (0, 0, String::new()),
        BlockKind::Lesson(n) => (1, n, name.to_string()),
        BlockKind::Unknown => (2, 0, name.to_string()),
    }
}

/// Pick the current copy (highest REV) of every block. Blocks with an unreadable REV lose to any numbered one.
pub fn current_blocks(parsed: &Parsed) -> Vec<RawBlock> {
    let mut best: BTreeMap<String, &RawBlock> = BTreeMap::new();
    for b in &parsed.blocks {
        let take = match best.get(&b.name) {
            None => true,
            // A later copy with the same REV wins, matching "the copy written last".
            Some(cur) => b.rev.unwrap_or(0) >= cur.rev.unwrap_or(0),
        };
        if take {
            best.insert(b.name.clone(), b);
        }
    }
    let mut v: Vec<RawBlock> = best.into_values().cloned().collect();
    v.sort_by_key(|b| order_key(&b.name));
    v
}

impl Memory {
    pub fn from_parsed(parsed: &Parsed) -> Self {
        let blocks = current_blocks(parsed);
        let course = blocks
            .iter()
            .find(|b| b.name == "COURSE")
            .map(CourseView::from_block);
        let lessons = blocks.iter().filter_map(LessonView::from_block).collect();
        Memory {
            blocks,
            course,
            lessons,
        }
    }

    pub fn lesson(&self, id: &str) -> Option<&LessonView> {
        self.lessons.iter().find(|l| l.id == id)
    }
    pub fn block(&self, name: &str) -> Option<&RawBlock> {
        self.blocks.iter().find(|b| b.name == name)
    }
}

pub fn sort_block_names(names: &mut [String]) {
    names.sort_by_key(|n| order_key(n));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_concept_value() {
        let v = split_value(
            "Internal energy :: energy stored at molecular level :: source: R01 slide 5 | objectives: O1",
            false,
        );
        assert_eq!(
            v.head,
            vec!["Internal energy", "energy stored at molecular level"]
        );
        assert_eq!(v.field("source"), Some("R01 slide 5"));
        assert_eq!(v.field("objectives"), Some("O1"));
    }

    #[test]
    fn splits_index_value() {
        let v = split_value("title: First law | status: COMPLETE | rev: 1 | bank: 14", true);
        assert_eq!(v.field("title"), Some("First law"));
        assert_eq!(v.field("rev"), Some("1"));
    }

    #[test]
    fn gap_status_and_supplement_closes() {
        let v = split_value("No worked example :: status: CLOSED by REF2", false);
        assert_eq!(v.field("status"), Some("CLOSED by REF2"));
        let s = split_value(
            "Derivation :: integrating P dV :: source: REF2 :: closes: G1",
            false,
        );
        assert_eq!(s.field("closes"), Some("G1"));
        assert_eq!(s.head.len(), 2);
    }

    #[test]
    fn classify_keys() {
        assert_eq!(
            classify_lesson_key("L05", "L05.question.P1"),
            Some(LessonKey::Item {
                group: "question".into(),
                id: "P1".into()
            })
        );
        assert_eq!(
            classify_lesson_key("L05", "L05.score.question.depth.max"),
            Some(LessonKey::Scalar("score.question.depth.max".into()))
        );
        assert_eq!(classify_lesson_key("L05", "L06.title"), None);
    }
}
