// SPDX-License-Identifier: MPL-2.0
//! Authoring data stays in the private session. Only the explicit export builds a package.
use crate::{document::Document, packages::*};
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
};

impl Document {
    pub fn edition_id(&self) -> &str {
        match &self.source {
            crate::packages::Source::Imported { id, .. } => id,
            crate::packages::Source::Package { key, data: None } => key,
            _ => &self.source.package().unwrap().meta.id,
        }
    }
    pub fn work(&self) -> &str {
        self.source
            .package()
            .map_or_else(|| self.edition_id(), |p| &p.meta.work)
    }
    pub fn scheme(&self) -> &str {
        self.source
            .package()
            .map_or_else(|| self.edition_id(), |p| &p.meta.scheme)
    }
    pub fn related(&self, other: &Self) -> bool {
        self.source.available()
            && other.source.available()
            && self.work() == other.work()
            && self.edition_id() != other.edition_id()
    }
    pub fn row(&self, pos: usize) -> usize {
        self.paragraphs
            .partition_point(|&v| v <= pos)
            .saturating_sub(1)
    }
    pub fn anchors(&self, n: usize) -> Vec<String> {
        if let Some(p) = self.source.package() {
            if let Some(keys) = p.anchors.get(n) {
                return keys.clone();
            }
            if let Some(v) = &p.volume {
                return vec![v.sections[n].clone()];
            }
        }
        vec![format!("p{}", n + 1)]
    }
    pub fn alignment(&self) -> Option<&crate::alignment::Alignment> {
        self.source.package()?.alignment.as_ref()
    }
    pub fn linked_anchors(&self, pos: usize) -> Vec<String> {
        if let Some(seg) = self.alignment().and_then(|m| m.at(pos)) {
            return seg.anchors.clone();
        }
        self.anchors(self.row(pos))
    }
    pub fn linked_position(&self, keys: &[String], to: &Self) -> Option<usize> {
        if !self.related(to) || self.scheme() != to.scheme() {
            return None;
        }
        if let Some(map) = to.alignment() {
            return map.target(keys);
        }
        to.paragraphs.get(to.row_for(keys)?).copied()
    }
    #[cfg(test)]
    pub fn corresponding(&self, n: usize, to: &Self) -> Option<usize> {
        self.linked_position(&self.anchors(n), to)
            .map(|pos| to.row(pos))
    }
    fn row_for(&self, keys: &[String]) -> Option<usize> {
        if let Some(p) = self.source.package() {
            if !p.anchors.is_empty() {
                return p
                    .anchors
                    .iter()
                    .position(|a| a.iter().any(|v| keys.contains(v)));
            }
            if let Some(v) = &p.volume {
                return v.sections.iter().position(|v| keys.contains(v));
            }
        }
        keys.iter().find_map(|k| {
            k.strip_prefix('p')?
                .parse::<usize>()
                .ok()?
                .checked_sub(1)
                .filter(|&i| i < self.paragraphs.len())
        })
    }
    pub fn passages(&self, blank: bool) -> Vec<Passage> {
        self.paragraphs
            .iter()
            .enumerate()
            .map(|(i, &start)| {
                let end = self
                    .paragraphs
                    .get(i + 1)
                    .copied()
                    .unwrap_or(self.source.text().len());
                Passage {
                    address: self.source.volume().map(|v| v.sections[i].clone()),
                    anchors: self.anchors(i),
                    text: if blank {
                        String::new()
                    } else {
                        self.source.text()[start..end]
                            .trim()
                            .lines()
                            .collect::<Vec<_>>()
                            .join(" ")
                    },
                    stage: Stage::Draft,
                }
            })
            .collect()
    }
}
impl Passage {
    pub fn empty(index: usize) -> Self {
        Self {
            address: None,
            anchors: vec![format!("p{}", index + 1)],
            text: String::new(),
            stage: Stage::Draft,
        }
    }
}
impl Manuscript {
    pub fn new_book() -> Self {
        let id = fresh_id();
        Self {
            meta: Metadata {
                work: fresh_id(),
                scheme: id.clone(),
                id,
                title: String::new(),
                author: String::new(),
                study_language: String::new(),
                translation_language: None,
                explanation_language: None,
                kind: Resource::Book,
                distribution: Distribution::Private,
                format: Format::Passages,
                schema: 2,
                dependencies: vec![],
                version: "1.0.0".into(),
                edition: None,
                editor: None,
                translator: None,
                translated_from: None,
                license: None,
                rights_holder: None,
                source: None,
                source_license: None,
                publisher: None,
                date: None,
                description: None,
                credit: None,
                aliases: None,
                citation: None,
                parts: None,
            },
            rows: vec![Passage::empty(0)],
        }
    }
    pub fn from_doc(doc: &Document, translate: bool) -> Self {
        let mut book = Self::new_book();
        let m = &mut book.meta;
        m.title = doc.title.clone();
        m.work = doc.work().into();
        m.scheme = doc.scheme().into();
        book.rows = doc.passages(translate);
        if translate {
            m.kind = Resource::Translation;
            m.translated_from = Some(doc.edition_id().into());
            m.source = Some(doc.edition_id().into());
            if let Some(p) = doc.source.package() {
                m.study_language = p.meta.study_language.clone();
                m.author = p.meta.author.clone();
                m.date = p.meta.date.clone();
                m.parts = p.meta.parts.clone();
                m.citation = p.meta.citation.clone();
                m.source_license = p.meta.license.clone();
                m.source = p.meta.source.clone().or(m.source.take());
            }
        }
        book
    }
    pub fn entries_text(&self) -> String {
        self.rows
            .iter()
            .map(|r| r.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }
    pub fn progress(&self) -> String {
        if self.meta.kind == Resource::Dictionary {
            return format!(
                "{} entries",
                self.rows.iter().filter(|p| !p.text.is_empty()).count()
            );
        }
        let filled = self.rows.iter().filter(|p| !p.text.is_empty()).count();
        let done = self
            .rows
            .iter()
            .filter(|p| p.stage == Stage::Finished && !p.text.is_empty())
            .count();
        format!("{filled}/{} written   ·   {done} finished", self.rows.len())
    }
    pub fn import(&mut self, text: String, tsv: bool) -> Result<()> {
        ensure!(
            !text.trim().is_empty() && !text.contains('\0'),
            "Choose a nonempty UTF-8 file."
        );
        if self.meta.kind == Resource::Dictionary {
            ensure!(tsv, "Choose a dictionary TSV.");
            let dict = Package::parse(self.meta.clone(), text)?;
            self.rows = dict
                .text
                .lines()
                .enumerate()
                .map(|(n, line)| Passage {
                    text: line.into(),
                    stage: Stage::Finished,
                    ..Passage::empty(n)
                })
                .collect();
            return Ok(());
        }
        let mut rows = if tsv {
            let mut meta = self.meta.clone();
            meta.format = Format::Sections;
            meta.parts = None;
            let doc = Document::package(Package::parse(meta, text)?);
            doc.passages(false)
        } else {
            Document::new(String::new(), text).passages(false)
        };
        ensure!(!rows.is_empty(), "No passages found.");
        if self.meta.kind == Resource::Translation {
            ensure!(
                tsv,
                "Use an addressed TSV for a translation. Paragraph order alone cannot establish correspondence."
            );
            let mut target = self.rows.clone();
            for row in rows {
                let dest = target
                    .iter_mut()
                    .find(|r| r.address == row.address)
                    .context("Unknown source reference.")?;
                dest.text = row.text;
            }
            rows = target;
        }
        self.rows = rows;
        Ok(())
    }
    fn release(&self) -> Result<Self> {
        self.meta.validate(true)?;
        let mut copy = self.clone();
        copy.rows.retain(|r| !r.text.trim().is_empty());
        ensure!(
            !copy.rows.is_empty(),
            "Write at least one passage before exporting."
        );
        if self.meta.kind != Resource::Translation {
            ensure!(
                copy.rows.len() == self.rows.len(),
                "Complete all original passages before exporting."
            );
        }
        if let Some(parts) = &mut copy.meta.parts {
            parts.retain(|p| {
                copy.rows.iter().any(|r| {
                    r.address
                        .as_ref()
                        .is_some_and(|a| a.starts_with(&format!("{}.", p.number)))
                })
            });
        }
        copy.render(false)?;
        Ok(copy)
    }
    pub fn check_export(&self) -> Result<usize> {
        Ok(self.release()?.rows.len())
    }
    pub fn export(&self, parent: &Path) -> Result<PathBuf> {
        let copy = self.release()?;
        let dir = parent.join(format!("{}.losbook", self.meta.id));
        // Never replace an existing publication. Write the manifest last.
        fs::create_dir(&dir).context("Choose a folder without this edition.")?;
        if self.meta.kind == Resource::Dictionary {
            fs::write(dir.join("entries.tsv"), copy.entries_text())?;
        } else {
            fs::write(
                dir.join("passages.json"),
                serde_json::to_vec_pretty(&copy.rows)?,
            )?;
        }
        fs::write(
            dir.join("manifest.json"),
            serde_json::to_vec_pretty(&copy.meta)?,
        )?;
        Package::load(&dir)?;
        Ok(dir)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Field {
    Title,
    Author,
    Language,
    Output,
    Evidence,
    Translator,
    Description,
    Date,
    Edition,
    Editor,
    Publisher,
    Version,
    Work,
    Scheme,
    Citation,
    License,
    Holder,
    Source,
    SourceLicense,
    Credit,
}
use Field::*;
pub const TABS: [&str; 4] = ["Book", "Edition", "Rights", "Share"];
pub const FIELDS: [&[(Field, &str)]; 4] = [
    &[
        (Title, "Title"),
        (Language, "Study language"),
        (Author, "Original author"),
        (Translator, "Translator"),
        (Description, "Description"),
        (Date, "Composition date"),
        (Output, "Explained in"),
    ],
    &[
        (Edition, "Edition"),
        (Editor, "Editor"),
        (Publisher, "Publisher"),
        (Version, "Version"),
        (Citation, "Citation prefix"),
        (Work, "Work ID"),
        (Scheme, "Reference scheme"),
    ],
    &[
        (License, "License / terms"),
        (Holder, "Rights holder"),
        (Source, "Source / URL"),
        (SourceLicense, "Source license"),
        (Credit, "Attribution"),
    ],
    &[(Evidence, "Rights evidence")],
];
pub struct Form {
    pub book: Manuscript,
    pub editing: Option<usize>,
    pub original: Option<usize>,
    pub tab: usize,
    pub error: String,
    pub confirmed: bool,
    pub human: bool,
    pub evidence: String,
}
impl Form {
    pub fn new(book: Manuscript) -> Self {
        Self {
            book,
            editing: None,
            original: None,
            tab: 0,
            error: String::new(),
            confirmed: false,
            human: false,
            evidence: String::new(),
        }
    }
    pub fn locked(&self, f: Field) -> bool {
        matches!(f, Work | Scheme) && (self.original.is_some() || self.editing.is_some())
            || f == Translator && self.book.meta.kind != Resource::Translation
    }
    pub fn value(&self, f: Field) -> &str {
        let m = &self.book.meta;
        match f {
            Title => return &m.title,
            Author => return &m.author,
            Language => return &m.study_language,
            Output => return m.target_language().unwrap_or(""),
            Evidence => return &self.evidence,
            Version => return &m.version,
            Work => return &m.work,
            Scheme => return &m.scheme,
            Translator => &m.translator,
            Description => &m.description,
            Date => &m.date,
            Edition => &m.edition,
            Editor => &m.editor,
            Publisher => &m.publisher,
            Citation => &m.citation,
            License => &m.license,
            Holder => &m.rights_holder,
            Source => &m.source,
            SourceLicense => &m.source_license,
            Credit => &m.credit,
        }
        .as_deref()
        .unwrap_or("")
    }
    pub fn set(&mut self, f: Field, value: &str) {
        if self.locked(f) || self.value(f) == value.trim() {
            return;
        }
        self.confirmed = false;
        let m = &mut self.book.meta;
        let s = value.trim().to_owned();
        let opt = (!s.is_empty()).then(|| s.clone());
        match f {
            Title => m.title = s,
            Author => m.author = s,
            Language => m.study_language = crate::languages::resolve(&s).unwrap_or(&s).to_owned(),
            Output => {
                let id = opt.map(|v| crate::languages::resolve(&v).unwrap_or(&v).to_owned());
                if m.kind == Resource::Translation {
                    m.translation_language = id
                } else {
                    m.explanation_language = id
                }
            }
            Evidence => self.evidence = s,
            Version => m.version = s,
            Work => m.work = s,
            Scheme => m.scheme = s,
            Translator => m.translator = opt,
            Description => m.description = opt,
            Date => m.date = opt,
            Edition => m.edition = opt,
            Editor => m.editor = opt,
            Publisher => m.publisher = opt,
            Citation => m.citation = opt,
            License => m.license = opt,
            Holder => m.rights_holder = opt,
            Source => m.source = opt,
            SourceLicense => m.source_license = opt,
            Credit => m.credit = opt,
        }
    }
}

impl Form {
    pub fn submission(&self) -> Result<Vec<u8>> {
        ensure!(
            self.book.meta.distribution == Distribution::Community,
            "Choose Community under Rights."
        );
        ensure!(
            self.confirmed && self.human,
            "Confirm rights and human authorship."
        );
        ensure!(
            (5..=2400).contains(&self.evidence.trim().encode_utf16().count()),
            "Enter rights evidence for the reviewer."
        );
        let copy = self.book.release()?;
        let mut files = std::collections::BTreeMap::new();
        files.insert("manifest.json", serde_json::to_string(&copy.meta)?);
        if copy.meta.kind == Resource::Dictionary {
            files.insert("entries.tsv", copy.entries_text());
        } else {
            ensure!(
                copy.rows.iter().all(|r| r.stage == Stage::Finished),
                "Mark each written passage Finished before submitting."
            );
            files.insert("passages.json", serde_json::to_string(&copy.rows)?);
        }
        let body = serde_json::to_vec(
            &serde_json::json!({"files":files,"rights":true,"human":true,"evidence":self.evidence.trim()}),
        )?;
        ensure!(
            body.len() <= 8 * 1024 * 1024,
            "This submission exceeds 8 MiB."
        );
        Ok(body)
    }
}
