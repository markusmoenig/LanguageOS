// SPDX-License-Identifier: MPL-2.0
//! Books are data-only directories. No file names or executable instructions
//! from the manifest are passed through to the filesystem.
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dependency {
    pub id: String,
    pub requirement: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metadata {
    pub schema: u32,
    pub dependencies: Vec<Dependency>,
    pub id: String,
    pub title: String,
    pub author: String,
    pub study_language: String,
    pub translation_language: Option<String>,
    pub explanation_language: Option<String>,
    pub edition: Option<String>,
    pub credit: Option<String>,
    pub aliases: Option<Vec<String>>,
    pub format: Format,
    pub kind: Resource,
    pub work: String,
    pub version: String,
    pub scheme: String,
    pub distribution: Distribution,
    pub translator: Option<String>,
    pub translated_from: Option<String>,
    pub editor: Option<String>,
    pub publisher: Option<String>,
    pub description: Option<String>,
    pub date: Option<String>,
    pub license: Option<String>,
    pub rights_holder: Option<String>,
    pub source: Option<String>,
    pub source_license: Option<String>,
    pub citation: Option<String>,
    pub parts: Option<Vec<Part>>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Plain,
    Sections,
    Passages,
    Entries,
    Words,
    Topics,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub number: u32,
    pub label: String,
    pub author: Option<String>,
    pub citation: Option<String>,
    pub zero_label: Option<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Resource {
    Book,
    Translation,
    Grammar,
    Dictionary,
    Script,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Distribution {
    Private,
    Community,
    Commercial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    Draft,
    Reviewed,
    Finished,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Passage {
    pub address: Option<String>,
    pub anchors: Vec<String>,
    pub text: String,
    pub stage: Stage,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Manuscript {
    pub meta: Metadata,
    pub rows: Vec<Passage>,
}
pub fn fresh_id() -> String {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).expect("OS random identifier");
    format!("los.{:032x}", u128::from_be_bytes(bytes))
}
pub struct Chapter {
    pub book: u32,
    pub number: u32,
    pub label: String,
    pub start: usize,
}
pub struct Volume {
    pub sections: Vec<String>,
    pub chapters: Vec<Chapter>,
}
impl Volume {
    pub fn chapter_at(&self, pos: usize) -> usize {
        self.chapters
            .partition_point(|c| c.start <= pos)
            .saturating_sub(1)
    }
}
pub struct Package {
    pub(crate) styles: Option<crate::styles::Styles>,
    pub(crate) publication: Option<crate::publication::Publication>,
    pub(crate) component: Option<Box<crate::publication::Component>>,
    pub lexicon: Option<crate::latin::Lexicon>,
    pub topics: Vec<crate::study::Topic>,
    pub meta: Metadata,
    pub text: String,
    pub volume: Option<Volume>,
    pub key: String,
    pub anchors: Vec<Vec<String>>,
    pub alignment: Option<crate::alignment::Alignment>,
    pub(crate) entries: crate::lexicon::Entries,
}
impl Metadata {
    pub fn part(&self, n: u32) -> Option<&Part> {
        self.parts.as_ref()?.iter().find(|p| p.number == n)
    }
    pub fn part_label(&self, n: u32) -> String {
        self.part(n)
            .map_or_else(|| n.to_string(), |p| p.label.clone())
    }
    pub fn verse_numbers(&self) -> bool {
        self.scheme == "bible.book-chapter-verse"
    }
    pub fn section_label<'a>(&self, address: &'a str) -> std::borrow::Cow<'a, str> {
        if self.verse_numbers()
            && let Some((_, cv)) = address.split_once('.')
        {
            cv.replace('.', ":").into()
        } else if self.scheme == "classics.division.passage"
            && let Some((_, passage)) = address.split_once('.')
        {
            passage.into()
        } else {
            address.into()
        }
    }
    pub fn prefix(&self, book: u32) -> &str {
        self.part(book)
            .and_then(|p| p.citation.as_deref())
            .or(self.citation.as_deref())
            .unwrap_or(&self.title)
    }
    pub fn languages(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.subject()).chain(self.target_language())
    }
    pub fn subject(&self) -> &str {
        &self.study_language
    }
    pub fn target_language(&self) -> Option<&str> {
        self.translation_language
            .as_deref()
            .or(self.explanation_language.as_deref())
    }
    pub fn direction(&self) -> String {
        self.languages()
            .map(|id| crate::languages::name(id, 0))
            .collect::<Vec<_>>()
            .join(" → ")
    }
    pub fn matches(&self, q: &str) -> bool {
        self.languages().any(|id| crate::languages::matches(id, q))
            || [&self.title, &self.author, &self.study_language, &self.id]
                .into_iter()
                .chain([&self.work, &self.scheme])
                .chain(self.translator.iter())
                .chain(self.editor.iter())
                .chain(self.publisher.iter())
                .chain(self.edition.iter())
                .chain(self.license.iter())
                .chain(self.aliases.iter().flatten())
                .any(|s| s.to_lowercase().contains(q))
            || format!("{:?}", self.kind).to_lowercase().contains(q)
    }
}
impl Metadata {
    pub fn validate(&self, release: bool) -> Result<()> {
        ensure!(
            self.languages().all(crate::languages::known),
            "Choose a language from the suggestions."
        );
        ensure!(
            (self.kind == Resource::Translation) == self.translation_language.is_some()
                && (self.kind != Resource::Translation || self.explanation_language.is_none()),
            "Choose the translation language for a translation only."
        );
        ensure!(
            self.kind != Resource::Dictionary || self.explanation_language.is_some(),
            "Choose a definition language."
        );
        let valid = |s: &str| {
            !s.is_empty()
                && s.len() <= 180
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        };
        ensure!(
            valid(&self.id) && valid(&self.work) && valid(&self.scheme),
            "Use letters, digits, dot, dash or underscore for IDs and scheme."
        );
        ensure!(
            [&self.title, &self.study_language, &self.version]
                .iter()
                .all(|s| !s.trim().is_empty()),
            "Enter a title, language and version."
        );
        ensure!(
            (self.kind == Resource::Dictionary)
                == matches!(self.format, Format::Entries | Format::Words)
                && (!matches!(self.format, Format::Topics)
                    || matches!(self.kind, Resource::Grammar | Resource::Script)),
            "Invalid resource format"
        );
        ensure!(
            self.schema == 2,
            "Unsupported resource schema {}",
            self.schema
        );
        let v = semver::Version::parse(&self.version).context("Use a version such as 1.0.0")?;
        ensure!(
            v.build.is_empty(),
            "Omit build metadata from release versions."
        );
        let mut seen = HashSet::new();
        for dep in &self.dependencies {
            ensure!(
                valid(&dep.id) && dep.id != self.id && seen.insert(&dep.id),
                "Invalid dependency {}",
                dep.id
            );
            semver::VersionReq::parse(&dep.requirement).context("Invalid version requirement")?;
        }
        if self.kind == Resource::Translation {
            ensure!(
                self.translated_from
                    .as_deref()
                    .is_none_or(|id| valid(id) && id != self.id),
                "Choose a distinct source edition."
            );
            ensure!(
                matches!(self.format, Format::Sections | Format::Passages),
                "A translation needs explicit passage references."
            );
        } else {
            ensure!(
                self.translated_from.is_none(),
                "Only translations have a source edition."
            );
        }
        if release {
            ensure!(
                self.distribution != Distribution::Private,
                "Choose Community or Commercial on the Rights tab."
            );
            ensure!(
                !self.author.trim().is_empty(),
                "Enter the author or Anonymous."
            );
            let present = |s: &Option<String>| s.as_ref().is_some_and(|s| !s.trim().is_empty());
            ensure!(
                present(&self.license)
                    && present(&self.rights_holder)
                    && present(&self.source)
                    && present(&self.credit),
                "Supply the license, rights holder, source and attribution."
            );
            if self.kind == Resource::Translation {
                ensure!(
                    present(&self.translator) && present(&self.source_license),
                    "Supply the translator and source license."
                );
            }
        }
        Ok(())
    }
}
impl Package {
    pub(crate) fn visible(&self, range: std::ops::Range<usize>) -> &str {
        match &self.styles {
            Some(styles) => styles.slice(range),
            None => &self.text[range],
        }
    }
    pub(crate) fn load(dir: &Path) -> Result<Self> {
        Self::from_files(crate::repository::folder(dir)?)
    }
    pub(crate) fn from_files(mut files: crate::repository::Files) -> Result<Self> {
        let meta: Metadata = serde_json::from_str(
            &files
                .remove("manifest.json")
                .context("Missing manifest.json")?,
        )?;
        meta.validate(meta.distribution != Distribution::Private)?;
        if matches!(meta.format, Format::Words) {
            let lines = files
                .remove("DICTLINE.GEN")
                .context("Missing WORDS entries")?;
            let mut extra = files
                .remove("EXTRA.GEN")
                .context("Missing supplementary WORDS entries")?;
            extra.push('\n');
            extra.push_str(&lines);
            let lines = extra;
            let rules = files
                .remove("INFLECTS.LAT")
                .context("Missing WORDS rules")?;
            let unique = files
                .remove("UNIQUES.LAT")
                .context("Missing WORDS exceptions")?;
            files
                .remove("LICENCE.txt")
                .context("Missing WORDS license")?;
            files.remove("README.md");
            files.remove("SHA256SUMS");
            ensure!(files.is_empty(), "Unexpected WORDS files");
            let key = format!(
                "{}:{}",
                meta.id,
                crate::repository::digest(
                    [lines.as_bytes(), rules.as_bytes(), unique.as_bytes()]
                        .concat()
                        .as_slice()
                )
            );
            let lexicon = crate::latin::Lexicon::parse(&lines, &rules, unique)?;
            let text = meta
                .description
                .clone()
                .unwrap_or_else(|| meta.title.clone());
            return Ok(Self {
                meta,
                key,
                text,
                styles: None,
                publication: None,
                component: None,
                lexicon: Some(lexicon),
                topics: vec![],
                volume: None,
                entries: Default::default(),
                anchors: vec![],
                alignment: None,
            });
        }
        let file = match meta.format {
            Format::Plain => "text.txt",
            Format::Sections => "sections.tsv",
            Format::Passages => "passages.json",
            Format::Entries => "entries.tsv",
            Format::Topics => "topics.json",
            Format::Words => unreachable!(),
        };
        let data = files.remove(file).context(file)?;
        files.remove("README.md");
        let forms = if matches!(meta.format, Format::Entries) {
            files.remove("forms.tsv")
        } else {
            None
        };
        let map = files.remove("alignment.tsv");
        let index = files.remove("publication.json");
        let styles = files.remove("styles.json");
        ensure!(
            styles.is_none()
                || (meta.kind == Resource::Book
                    && matches!(meta.format, Format::Sections | Format::Plain)),
            "Styles require a plain or sectioned book"
        );
        ensure!(
            index.is_none() || matches!(meta.format, Format::Sections),
            "Publication requires sections"
        );
        ensure!(
            files.is_empty() && (map.is_none() || matches!(meta.format, Format::Passages)),
            "Unexpected package files"
        );
        if matches!(meta.format, Format::Passages) {
            let rows = serde_json::from_str(&data)?;
            let book = Manuscript { meta, rows };
            let mut p = book.render(false)?;
            if let Some(map) = map {
                p.alignment = Some(
                    crate::alignment::Alignment::parse(&map, &book.rows)
                        .context("alignment.tsv")?,
                );
            }
            return Ok(p);
        }
        let mut book = Self::parse(meta, data)?;
        if let Some(forms) = forms {
            book.entries.forms(&forms).context("forms.tsv")?;
        }
        if let Some(styles) = styles {
            book.styles =
                Some(crate::styles::Styles::parse(&book.text, &styles).context("styles.json")?);
        }
        if let Some(index) = index {
            book.publication =
                Some(crate::publication::parse(&book, &index).context("publication.json")?);
        }
        Ok(book)
    }
    pub fn parse(meta: Metadata, data: String) -> Result<Self> {
        let mut topics = Vec::new();
        let mut entries = crate::lexicon::Entries::default();
        let (text, volume) = match meta.format {
            Format::Words => anyhow::bail!("WORDS requires the complete data package"),
            Format::Topics => {
                topics = serde_json::from_str::<Vec<crate::study::Topic>>(&data)?;
                let mut seen = HashSet::new();
                ensure!(
                    !topics.is_empty()
                        && topics.iter().all(|t| !t.label.trim().is_empty()
                            && !t.body.trim().is_empty()
                            && !t.title.trim().is_empty()
                            && seen.insert(&t.label)),
                    "Invalid grammar topic"
                );
                (
                    topics
                        .iter()
                        .map(|t| format!("{}  {}\n{}", t.label, t.title, t.body))
                        .collect::<Vec<_>>()
                        .join("\n\n"),
                    None,
                )
            }
            Format::Entries => {
                entries = crate::lexicon::Entries::parse(&data)?;
                (data, None)
            }
            Format::Plain => (data, None),
            Format::Passages => anyhow::bail!("Use a passage list."),
            Format::Sections => {
                let mut text = String::new();
                let mut sections = vec![];
                let mut chapters = vec![];
                let mut last = None;
                for (i, line) in data.lines().enumerate() {
                    let (address, content) = line
                        .split_once('\t')
                        .with_context(|| format!("missing tab at line {}", i + 1))?;
                    let mut fields = address.split('.').map(|s| s.parse::<u32>().ok());
                    let (Some(Some(b)), Some(Some(c)), section, None) =
                        (fields.next(), fields.next(), fields.next(), fields.next())
                    else {
                        anyhow::bail!("invalid reference at line {}", i + 1)
                    };
                    // Chapter-only editions retain their own citation precision.
                    let (s, canonical) = match section {
                        None => (None, format!("{b}.{c}")),
                        Some(Some(n)) => (Some(n), format!("{b}.{c}.{n}")),
                        Some(None) => anyhow::bail!("invalid section at line {}", i + 1),
                    };
                    ensure!(
                        !content.trim().is_empty()
                            && !content.contains('\r')
                            && address == canonical
                            && last.is_none_or(|prev: (u32, u32, Option<u32>)| prev.2.is_some()
                                == s.is_some()
                                && prev < (b, c, s)),
                        "empty, mixed, duplicate or unordered reference at line {}",
                        i + 1
                    );
                    if !text.is_empty() {
                        text.push_str("\n\n");
                    }
                    if last.is_none_or(|(book, chapter, _)| (book, chapter) != (b, c)) {
                        let label = meta.part_label(b);
                        let num = meta.chapter_label(b, c);
                        chapters.push(Chapter {
                            book: b,
                            number: c,
                            label: if meta.verse_numbers() {
                                format!("{label} {num}")
                            } else {
                                format!("{label}.{num}")
                            },
                            start: text.len(),
                        });
                    }
                    sections.push(address.to_owned());
                    text.push_str(content);
                    last = Some((b, c, s));
                }
                let mut seen = HashSet::new();
                for part in meta.parts.iter().flatten() {
                    ensure!(
                        seen.insert(part.number)
                            && !part.label.trim().is_empty()
                            && chapters.iter().any(|c| c.book == part.number),
                        "invalid part {}",
                        part.number
                    );
                }
                (text, Some(Volume { sections, chapters }))
            }
        };
        if meta.kind == Resource::Grammar && topics.is_empty() {
            topics = text
                .split("\n\n")
                .filter(|s| !s.trim().is_empty())
                .enumerate()
                .map(|(i, s)| crate::study::Topic {
                    label: format!("¶ {}", i + 1),
                    title: meta.title.clone(),
                    body: s.to_string(),
                    tables: vec![],
                    bold: vec![],
                })
                .collect();
        }
        // A text edit creates a fresh set of byte offsets. Renaming a directory does not.
        let key = format!("{}:{}", meta.id, crate::repository::digest(text.as_bytes()));
        Ok(Self {
            styles: None,
            publication: None,
            component: None,
            lexicon: None,
            topics,
            meta,
            text,
            volume,
            key,
            anchors: vec![],
            alignment: None,
            entries,
        })
    }
}
impl Metadata {
    pub fn chapter_label(&self, book: u32, chapter: u32) -> String {
        if chapter == 0
            && let Some(label) = self.part(book).and_then(|p| p.zero_label.as_ref())
        {
            return label.clone();
        }
        chapter.to_string()
    }
}

impl Manuscript {
    pub fn render(&self, editing: bool) -> Result<Package> {
        self.meta
            .validate(!editing && self.meta.distribution != Distribution::Private)?;
        if self.meta.kind == Resource::Dictionary {
            let data = self.entries_text();
            ensure!(
                !data.trim().is_empty(),
                "Import a TSV with a headword and definition on each line."
            );
            return Package::parse(self.meta.clone(), data);
        }
        ensure!(
            matches!(self.meta.format, Format::Passages),
            "Invalid manuscript format."
        );
        let structured = self
            .rows
            .first()
            .context("Add at least one passage.")?
            .address
            .is_some();
        let mut data = String::new();
        for row in &self.rows {
            ensure!(
                row.address.is_some() == structured && !row.text.contains(['\n', '\r', '\0']),
                "Use one line per passage and a consistent numbering system."
            );
            ensure!(
                !row.anchors.is_empty() && row.anchors.iter().all(|a| !a.trim().is_empty()),
                "A passage needs at least one work reference."
            );
            if !data.is_empty() {
                data.push_str(if structured { "\n" } else { "\n\n" });
            }
            if let Some(a) = &row.address {
                ensure!(!a.contains(['\t', '\n', '\r']), "Invalid passage address.");
                data.push_str(a);
                data.push('\t');
            }
            if row.text.trim().is_empty() {
                ensure!(editing, "Empty passages cannot be distributed.");
                data.push('…');
            } else {
                data.push_str(&row.text);
            }
        }
        let mut meta = self.meta.clone();
        meta.format = if structured {
            Format::Sections
        } else {
            Format::Plain
        };
        let mut p = Package::parse(meta, data)?;
        p.meta.format = Format::Passages;
        p.anchors = self.rows.iter().map(|r| r.anchors.clone()).collect();
        Ok(p)
    }
}
pub struct Catalog {
    pub(crate) store: Option<crate::repository::Store>,
    pub books: Vec<Package>,
    pub errors: Vec<String>,
}
impl Catalog {
    pub fn discover(extra: &[PathBuf]) -> Self {
        let mut local = Self::local(extra);
        match crate::repository::Store::configured() {
            Ok(store) => {
                let refresh = !store.remote();
                store.attach(local, refresh)
            }
            Err(e) => {
                local.errors.push(format!("Library: {e:#}"));
                local
            }
        }
    }
    pub(crate) fn local(extra: &[PathBuf]) -> Self {
        let mut roots = Vec::new();
        if let Some(paths) = std::env::var_os("LANGUAGEOS_BOOKS") {
            roots.extend(std::env::split_paths(&paths));
        } else if let Some(dir) = crate::repository::home() {
            roots.push(dir.join("books"));
        }
        Self::scan(&roots, extra)
    }
    pub fn scan(roots: &[PathBuf], extra: &[PathBuf]) -> Self {
        let mut paths = Vec::new();
        let mut errors = vec![];
        for root in roots {
            match fs::read_dir(root) {
                Ok(entries) => paths.extend(
                    entries
                        .filter_map(|e| e.ok())
                        .map(|e| e.path())
                        .filter(|p| p.extension().is_some_and(|ext| ext == "losbook")),
                ),
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    errors.push(format!("{}: {e}", root.display()))
                }
                _ => {}
            }
        }
        paths.extend_from_slice(extra);
        let mut paths: Vec<_> = paths
            .into_iter()
            .map(|p| p.canonicalize().unwrap_or(p))
            .collect();
        paths.sort();
        paths.dedup();
        let mut books = vec![];
        let mut ids = HashSet::new();
        for path in paths {
            match Package::load(&path) {
                Ok(p) if !ids.insert(p.meta.id.clone()) => {
                    errors.push(format!("Duplicate id {} at {}", p.meta.id, path.display()))
                }
                Ok(p) => books.push(p),
                Err(e) => errors.push(format!("{}: {e:#}", path.display())),
            }
        }
        Self {
            books,
            errors,
            store: None,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub enum Source {
    Draft {
        manuscript: Box<Manuscript>,
        #[serde(skip)]
        data: Option<Box<Package>>,
    },
    Imported {
        id: String,
        text: String,
    },
    Package {
        key: String,
        #[serde(skip)]
        data: Option<Box<Package>>,
    },
}
impl Source {
    pub fn package(&self) -> Option<&Package> {
        if let Self::Package { data, .. } | Self::Draft { data, .. } = self {
            data.as_deref()
        } else {
            None
        }
    }
    pub fn draft(&self) -> Option<&Manuscript> {
        if let Self::Draft { manuscript, .. } = self {
            Some(manuscript)
        } else {
            None
        }
    }
    pub fn volume(&self) -> Option<&Volume> {
        self.package()?.volume.as_ref()
    }
    pub fn available(&self) -> bool {
        !matches!(self, Self::Package { data: None, .. })
    }
    pub fn text(&self) -> &str {
        match self {
            Self::Imported { text, .. } => text,
            Self::Package { data, .. } | Self::Draft { data, .. } => {
                data.as_ref().map_or("", |p| p.text.as_str())
            }
        }
    }
}
