// SPDX-License-Identifier: MPL-2.0
//! Per-window Library navigation. Pages carry their own filter and scroll position.
use crate::{document::Document, packages::Resource};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub(crate) struct LibraryRow {
    pub primary: usize,
    pub translations: Vec<usize>,
    // Enter should still open the matching translation when only it matched.
    pub target: usize,
}

struct Entry<'a> {
    index: usize,
    id: &'a str,
    work: &'a str,
    kind: Resource,
    source: Option<&'a str>,
    subject: Option<&'a str>,
    target: Option<&'a str>,
    matches: bool,
}

// Group before filtering. Package indexes stay intact for installs, history and readers.
fn group(page: &Page, entries: Vec<Entry<'_>>) -> Vec<LibraryRow> {
    let mut originals = HashMap::new();
    let mut editions = HashMap::new();
    for e in entries.iter().filter(|e| e.kind == Resource::Book) {
        originals
            .entry(e.work)
            .or_insert((e.index, e.matches, e.subject));
        editions.insert((e.work, e.id), (e.index, e.matches, e.subject));
    }
    let mut children = HashMap::<usize, Vec<usize>>::new();
    let mut roots = Vec::new();
    for e in entries
        .into_iter()
        .filter(|e| e.kind.section() == page.section())
    {
        let target_ok = page
            .target_language
            .as_deref()
            .is_none_or(|t| Some(t) == e.target);
        if e.kind == Resource::Translation
            && let Some(&(parent, parent_matches, subject)) = e
                .source
                .and_then(|id| editions.get(&(e.work, id)))
                .or_else(|| originals.get(e.work))
        {
            if target_ok && page.accepts_subject(subject) && (parent_matches || e.matches) {
                children.entry(parent).or_default().push(e.index);
            }
        } else {
            // A translation installed on its own must still be readable.
            if page.accepts_subject(e.subject) {
                roots.push((e, target_ok));
            }
        }
    }
    roots
        .into_iter()
        .filter_map(|(e, target_ok)| {
            let translations = children.remove(&e.index).unwrap_or_default();
            let target = if target_ok && e.matches {
                e.index
            } else {
                *translations.first()?
            };
            Some(LibraryRow {
                primary: e.index,
                translations,
                target,
            })
        })
        .collect()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Destination {
    #[default]
    Discover,
    Mine,
    Updates,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Page {
    pub destination: Destination,
    pub listing: Option<String>,
    pub doc: Option<usize>,
    pub record: bool,
    pub filter: String,
    pub category: Option<Resource>,
    pub language: Option<String>,
    pub target_language: Option<String>,
    pub chapter: Option<usize>,
    pub scroll: f32,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Browser {
    pub current: Page,
    pub back: Vec<Page>,
    pub forward: Vec<Page>,
}
impl crate::Session {
    pub(crate) fn home_page(&self) -> Page {
        Page {
            destination: if self.store.is_some() {
                Destination::Discover
            } else {
                Destination::Mine
            },
            ..Page::default()
        }
    }

    pub(crate) fn language_counts(&self, target: bool) -> HashMap<String, usize> {
        let page = self
            .windows
            .last()
            .and_then(|w| w.browser.as_ref())
            .map(|b| &b.current);
        let mut counts = HashMap::new();
        let mut add = |m: &crate::packages::Metadata| {
            if target && page.is_some_and(|p| !p.accepts_subject(Some(m.subject()))) {
                return;
            }
            let lang = if target {
                m.target_language()
            } else {
                Some(m.subject())
            };
            if let Some(id) = lang {
                *counts.entry(id.to_owned()).or_default() += 1;
            }
        };
        if let Some(store) = &self.store
            && !page.is_some_and(|p| p.destination == Destination::Mine)
        {
            for item in &store.index.resources {
                add(&item.meta);
            }
        } else {
            for doc in &self.docs {
                if let Some(p) = doc.source.package() {
                    add(&p.meta);
                }
            }
        }
        counts
    }
    pub(crate) fn languages(&self, target: bool) -> Vec<String> {
        let mut list: Vec<_> = self.language_counts(target).into_keys().collect();
        list.sort_by(|a, b| {
            crate::languages::name(a, self.lang)
                .cmp(crate::languages::name(b, self.lang))
                .then(a.cmp(b))
        });
        list
    }
}
impl Resource {
    pub(crate) fn section(self) -> Self {
        match self {
            Self::Translation => Self::Book,
            other => other,
        }
    }
}
impl Page {
    pub(crate) fn section(&self) -> Resource {
        self.category.unwrap_or(Resource::Book).section()
    }

    fn accepts_subject(&self, subject: Option<&str>) -> bool {
        self.language.as_deref().is_none_or(|l| Some(l) == subject)
    }
    pub(crate) fn accepts_target(&self, meta: &crate::packages::Metadata) -> bool {
        self.target_language
            .as_deref()
            .is_none_or(|l| meta.target_language() == Some(l))
    }

    pub fn list(&self) -> Self {
        Self {
            destination: self.destination,
            category: self.category,
            language: self.language.clone(),
            target_language: self.target_language.clone(),
            ..Self::default()
        }
    }
    pub(crate) fn results(&self, store: &crate::repository::Store) -> Vec<LibraryRow> {
        let q = self.filter.trim().to_lowercase();
        let entries = store
            .index
            .resources
            .iter()
            .enumerate()
            .filter(|(i, _)| self.destination != Destination::Updates || store.updates(*i))
            .map(|(index, r)| {
                let m = &r.meta;
                Entry {
                    index,
                    id: &m.id,
                    work: &m.work,
                    kind: m.kind,
                    source: m.translated_from.as_deref(),
                    subject: Some(m.subject()),
                    target: m.target_language(),
                    matches: q.is_empty() || m.matches(&q),
                }
            })
            .collect();
        group(self, entries)
    }
}
impl Browser {
    pub fn visit(&mut self, next: Page) {
        if self.back.len() >= 64 {
            self.back.remove(0);
        }
        self.back.push(std::mem::replace(&mut self.current, next));
        self.forward.clear();
    }
    pub fn navigate(&mut self, delta: i32) {
        let (from, to) = if delta < 0 {
            (&mut self.back, &mut self.forward)
        } else {
            (&mut self.forward, &mut self.back)
        };
        if let Some(next) = from.pop() {
            to.push(std::mem::replace(&mut self.current, next));
        }
    }
    pub(crate) fn rows(&self, docs: &[Document]) -> Vec<LibraryRow> {
        let q = self.current.filter.trim().to_lowercase();
        let entries = docs
            .iter()
            .enumerate()
            .filter(|(_, d)| d.source.available())
            .map(|(index, d)| {
                let meta = d.source.package().map(|p| &p.meta);
                Entry {
                    index,
                    id: d.edition_id(),
                    work: d.work(),
                    kind: meta.map_or(Resource::Book, |m| m.kind),
                    source: meta.and_then(|m| m.translated_from.as_deref()),
                    subject: meta
                        .filter(|m| m.kind != Resource::Translation)
                        .map(|m| m.subject()),
                    target: meta.and_then(|m| m.target_language()),
                    matches: q.is_empty()
                        || d.title.to_lowercase().contains(&q)
                        || meta.is_some_and(|m| m.matches(&q)),
                }
            })
            .collect();
        let mut rows = group(&self.current, entries);
        rows.sort_by_cached_key(|row| docs[row.primary].title.to_lowercase());
        rows
    }
}
