// SPDX-License-Identifier: MPL-2.0
//! A publication indexes a single immutable edition. There is no second copy of
//! the teaching text in the archive and no child receipt to keep in sync.
mod template;
use crate::{
    latin,
    packages::{Format, Package, Resource},
    study::Topic,
};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
pub(crate) use template::{Template, Widget};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Role {
    Dictionary,
    Reverse,
    Grammar,
    Exercises,
    Commentary,
    Vocabulary,
    Script,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Index {
    schema: u32,
    lessons: u32,
    word_joiners: String,
    desk: Template,
    resources: Vec<Tool>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Tool {
    role: Role,
    title: String,
    follow_lesson: bool,
    study_language: Option<String>,
    explanation_language: Option<String>,
    entries: Option<Vec<Entry>>,
    topics: Option<Vec<Section>>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    keys: Vec<String>,
    span: [usize; 3],
    listed: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Section {
    label: String,
    title: String,
    rows: Vec<String>,
}

pub(crate) struct Publication {
    pub lessons: u32,
    pub desk: Template,
    pub start: usize,
    pub word_joiners: String,
    pub tools: Vec<Package>,
}
pub(crate) struct Component {
    pub parent: String,
    pub role: Role,
    pub sections: Vec<(u32, usize)>,
    pub follow_lesson: bool,
    word_joiners: Vec<char>,
    latin: bool,
    entries: HashMap<String, Vec<usize>>,
    glosses: Vec<Gloss>,
}
struct Gloss {
    head: String,
    head_bold: Vec<std::ops::Range<usize>>,
    definition: String,
    bold: Vec<std::ops::Range<usize>>,
    start: usize,
    listed: Option<(u32, usize)>,
}

impl Component {
    pub fn normalize(&self, s: &str) -> String {
        let word = s.trim().replace(self.word_joiners.as_slice(), "");
        if self.latin {
            crate::latin::key(&word).replace(['\u{306}', '\u{301}'], "")
        } else {
            crate::lexicon::key(&word)
        }
    }
    pub fn lookup(&self, word: &str) -> Vec<latin::Match> {
        let key = self.normalize(word);
        self.entries
            .get(&key)
            .into_iter()
            .flatten()
            .map(|&n| {
                let g = &self.glosses[n];
                latin::Match {
                    head: g.head.clone(),
                    head_bold: g.head_bold.clone(),
                    definition: g.definition.clone(),
                    bold: g.bold.clone(),
                    origin: Some((g.start, g.listed)),
                    ..Default::default()
                }
            })
            .collect()
    }
}

fn gloss_text(
    book: &Package,
    start: usize,
    end: usize,
    source_text: &mut String,
) -> Result<(String, Vec<std::ops::Range<usize>>)> {
    let raw = book
        .text
        .get(start..end)
        .context("Invalid entry boundaries")?;
    let content = raw.trim_start_matches([',', ' ']);
    let mut at = start + raw.len() - content.len();
    let mut text = String::new();
    let mut bold = vec![];
    for line in content.trim_end_matches([',', ' ']).split("\n\n") {
        source_text.push_str(line);
        source_text.push(' ');
        let range = at..at + line.len();
        if let Some(styles) = &book.styles {
            styles.append_bold(range.clone(), text.len(), &mut bold);
        }
        text.push_str(book.visible(range));
        text.push(' ');
        at += line.len() + 2;
    }
    source_text.pop();
    text.pop();
    ensure!(!text.trim().is_empty(), "Empty dictionary text");
    Ok((text, bold))
}

pub(crate) fn parse(book: &Package, data: &str) -> Result<Publication> {
    let index: Index = serde_json::from_str(data)?;
    let volume = book.volume.as_ref().context("Missing source")?;
    ensure!(
        book.meta.kind == Resource::Book
            && index.schema == 3
            && !index.resources.is_empty()
            && volume.chapters.iter().any(|c| c.book == index.lessons),
        "Invalid publication"
    );
    let mut pos = 0;
    let rows: HashMap<_, _> = volume
        .sections
        .iter()
        .zip(book.text.split("\n\n"))
        .map(|(a, s)| {
            let start = pos;
            pos += s.len() + 2;
            (a.as_str(), (start, s))
        })
        .collect();
    let at = |a: &str| -> Result<_> {
        let &(start, line) = rows.get(a).context("Unknown source paragraph")?;
        let ch = &volume.chapters[volume.chapter_at(start)];
        ensure!(ch.book == index.lessons, "Expected a lesson paragraph");
        Ok((ch.number, start, line))
    };
    let (_, start, _) = at(&index.desk.start)?;
    ensure!(
        index.word_joiners.chars().count() <= 16
            && !index
                .word_joiners
                .contains(|c: char| c.is_alphanumeric() || c.is_whitespace() || c.is_control()),
        "Invalid word joiners"
    );
    let mut roles = HashSet::new();
    let mut tools = vec![];
    for tool in index.resources {
        let role = tool.role;
        ensure!(roles.insert(role), "Duplicate publication role");
        let mut meta = book.meta.clone();
        meta.id = format!("{}.{role:?}", meta.id).to_ascii_lowercase();
        meta.work = meta.id.clone();
        meta.title = tool.title;
        meta.parts = None;
        meta.citation = None;
        meta.aliases = None;
        meta.description = None;
        let mut source = Component {
            follow_lesson: tool.follow_lesson,
            word_joiners: index.word_joiners.chars().collect(),
            latin: role == Role::Dictionary && book.meta.subject() == "la",
            parent: book.key.clone(),
            role,
            sections: vec![],
            entries: HashMap::new(),
            glosses: vec![],
        };
        let mut text = String::new();
        let mut topics = vec![];
        if matches!(role, Role::Dictionary | Role::Reverse) {
            meta.kind = Resource::Dictionary;
            meta.format = Format::Entries;
            meta.study_language = tool
                .study_language
                .context("Missing dictionary direction")?;
            meta.explanation_language = tool.explanation_language;
            let languages: Vec<_> = meta.languages().collect();
            ensure!(
                languages.len() == 2
                    && languages.iter().all(|id| crate::languages::known(id))
                    && languages[usize::from(role == Role::Reverse)] == book.meta.subject()
                    && tool.topics.is_none()
                    && !tool.follow_lesson,
                "Invalid dictionary direction or data"
            );
            let mut last = 0;
            for entry in tool.entries.context("Missing entries")? {
                let [start, split, end] = entry.span;
                ensure!(
                    start >= last
                        && start < split
                        && split < end
                        && end - start <= 65536
                        && !entry.keys.is_empty(),
                    "Invalid entry span"
                );
                last = end;
                let (head, head_bold) = gloss_text(book, start, split, &mut text)?;
                text.push('\t');
                let (definition, bold) = gloss_text(book, split, end, &mut text)?;
                text.push('\n');
                let listed = entry
                    .listed
                    .map(|a| at(&a).map(|(n, offset, _)| (n, offset)))
                    .transpose()?;
                for word in entry.keys {
                    let key = source.normalize(&word);
                    ensure!(!key.is_empty(), "Empty lookup key");
                    for key in crate::lexicon::keys(key) {
                        let ids = source.entries.entry(key).or_default();
                        if ids.last() != Some(&source.glosses.len()) {
                            ids.push(source.glosses.len());
                        }
                    }
                }
                source.glosses.push(Gloss {
                    head,
                    head_bold,
                    definition,
                    bold,
                    start,
                    listed,
                });
            }
        } else {
            meta.kind = if role == Role::Script {
                Resource::Script
            } else {
                Resource::Grammar
            };
            meta.format = Format::Topics;
            ensure!(
                tool.entries.is_none()
                    && tool.study_language.is_none()
                    && tool.explanation_language.is_none(),
                "Unexpected guide fields"
            );
            let mut seen = HashSet::new();
            let mut last = None;
            for section in tool.topics.context("Missing guide sections")? {
                ensure!(
                    !section.title.trim().is_empty()
                        && !section.label.trim().is_empty()
                        && seen.insert(section.label.clone()),
                    "Invalid section label or title"
                );
                let mut body = String::new();
                let mut tables = vec![];
                let mut bold = vec![];
                text.push_str(&format!("{}  {}\n", section.label, section.title));
                let mut lesson = None;
                let mut continuation = None;
                for a in section.rows {
                    let (n, offset, line) = at(&a)?;
                    ensure!(
                        last.is_none_or(|p| p < offset) && lesson.is_none_or(|l| l == n),
                        "Unordered or mixed lesson"
                    );
                    last = Some(offset);
                    if lesson.is_none() {
                        source.sections.push((n, offset));
                        lesson = Some(n);
                    }
                    text.push_str(line);
                    text.push('\n');
                    let range = offset..offset + line.len();
                    if let Some((expected, end)) = continuation {
                        ensure!(offset == expected, "Missing table row in topic");
                        continuation = (range.end < end).then_some((range.end + 2, end));
                        continue;
                    }
                    if let Some(table) = book.styles.as_ref().and_then(|s| s.table_at(offset)) {
                        ensure!(table.span.start == offset, "Topic starts inside table");
                        continuation =
                            (range.end < table.span.end).then_some((range.end + 2, table.span.end));
                        tables.push((body.len(), table.clone()));
                        body.push_str(&table.plain.replace(['\n', '\t'], " "));
                    } else {
                        if let Some(style) = &book.styles {
                            style.append_bold(range.clone(), body.len(), &mut bold);
                        }
                        body.push_str(book.visible(range));
                    }
                    body.push('\n');
                }
                text.push('\n');
                ensure!(continuation.is_none(), "Topic ends inside table");
                body.pop();
                let mut title = section.title;
                if let Some(style) = &book.styles {
                    style.strip_markers(&mut title);
                }
                ensure!(
                    !body.trim().is_empty() && !title.trim().is_empty(),
                    "Empty section"
                );
                topics.push(Topic {
                    label: section.label,
                    title,
                    body,
                    tables,
                    bold,
                });
            }
        }
        ensure!(!text.is_empty(), "Empty publication resource");
        meta.validate(false)?;
        // Use the source text, including transcription marks, for the stable
        // resource identity. Apply display-only changes after hashing.
        let key = format!(
            "{}:{}:{}",
            book.key,
            meta.id,
            crate::repository::digest(text.as_bytes())
        );
        if let Some(style) = &book.styles {
            style.strip_markers(&mut text);
        }
        tools.push(Package {
            styles: None,
            meta,
            key,
            text,
            topics,
            component: Some(Box::new(source)),
            publication: None,
            lexicon: None,
            volume: None,
            anchors: vec![],
            alignment: None,
            entries: Default::default(),
        });
    }
    index.desk.validate(&roles)?;
    Ok(Publication {
        desk: index.desk,
        start,
        word_joiners: index.word_joiners,
        lessons: index.lessons,
        tools,
    })
}
