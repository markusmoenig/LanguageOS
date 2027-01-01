// SPDX-License-Identifier: MPL-2.0
mod account;
#[cfg(test)]
pub(crate) mod author_tests;
pub(crate) use account::Account;
mod authoring;
mod course;
mod downloads;
mod markers;
pub(crate) mod news;
mod notebook;
mod workspaces;
use crate::author::{Field, Form};
use crate::library::Destination;
use crate::packages::{Distribution, Resource, Stage};
use crate::repository::{Change, Store};
use crate::{
    document::{Document, Span},
    latin,
    library::{Browser, Page},
    packages::{Catalog, Source},
    paint::{Canvas, Rect},
    skin::{Skin, WARM},
    study::Slip,
};
pub(crate) use markers::MarkerDrag;
pub(crate) use notebook::Chapter as WritingPage;
pub(crate) use notebook::{Journal, NotebookView, OBJECT, PageRow, Quote, ReferenceSelection};
pub use notebook::{PageCopy, WritingKey};
use serde::{Deserialize, Serialize};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
pub enum Kind {
    Reader,
    Dictionary,
    Grammar,
    Books,
    News,
    Notebook,
}
use Kind::*;
impl Kind {
    pub(crate) fn minimum(self) -> [f32; 2] {
        match self {
            Notebook => [362., 238.],
            Books => [348., 312.],
            News => [340., 230.],
            Reader => [370., 300.],
            Dictionary | Grammar => [335., 225.],
        }
    }
}

#[derive(Default)]
pub struct Layout {
    pub aligned: bool,
    pub peer: Option<usize>,
    pub width: f32,
    pub size: f32,
    pub items: Vec<(Span, Rect, bool)>,
    pub height: f32,
}
#[derive(Serialize, Deserialize)]
pub struct Window {
    pub kind: Kind,
    pub browser: Option<Browser>,
    pub(crate) notebook: Option<NotebookView>,
    #[serde(skip)]
    pub(crate) selection: ReferenceSelection,
    pub rect: Rect,
    pub doc: usize,
    pub span: Option<Span>,
    pub zoom: i32,
    pub scroll: f32,
    pub top: Option<usize>,
    pub jump: Option<usize>,
    pub linked: bool,
    pub resource: Option<usize>,
    #[serde(skip)]
    pub unmatched: bool,
    pub topic: Option<usize>,
    pub last_topic: usize,
    pub(crate) lesson: Option<u32>,
    pub(crate) no_topic: bool,
    pub topic_filter: String,
    #[serde(skip)]
    pub(crate) topic_hits: Option<Vec<crate::study::TopicHit>>,
    pub history: Vec<String>,
    pub position: usize,
    #[serde(skip)]
    pub limit: f32,
    #[serde(skip)]
    pub reveal: bool,
    #[serde(skip)]
    pub layout: Layout,
    #[serde(skip)]
    results: Option<Vec<latin::Match>>,
    #[serde(skip)]
    pub morphology: bool,
}
impl Kind {
    pub(crate) fn resource(self) -> Resource {
        match self {
            Grammar => Resource::Grammar,
            Dictionary => Resource::Dictionary,
            _ => Resource::Book,
        }
    }
    pub(crate) fn accepts(self, p: &crate::packages::Package) -> bool {
        self.resource() == p.meta.kind
            || (self == Grammar && p.meta.kind == Resource::Script && !p.topics.is_empty())
    }
}
impl Session {
    pub(crate) fn reference(&self, k: Kind) -> Option<usize> {
        let Some(reader) = self.windows.iter().rev().find(|w| w.kind == Reader) else {
            return self.reference_for(k, None, None);
        };
        let doc = self.docs.get(reader.doc)?;
        let language = doc.source.package().map(|p| p.meta.subject());
        self.reference_for(
            k,
            language,
            doc.source.package().and_then(|p| p.meta.target_language()),
        )
        .or_else(|| {
            self.windows
                .iter()
                .rev()
                .filter(|w| reader.linked && w.kind == Reader && w.linked)
                .find_map(|w| {
                    let other = self.docs.get(w.doc)?;
                    if !doc.related(other) {
                        return None;
                    }
                    self.reference_for(k, Some(other.source.package()?.meta.subject()), None)
                })
        })
    }
    fn reference_for(
        &self,
        k: Kind,
        language: Option<&str>,
        target: Option<&str>,
    ) -> Option<usize> {
        self.docs
            .iter()
            .enumerate()
            .filter_map(|(id, d)| {
                let p = d.source.package()?;
                (p.meta.kind == k.resource()
                    && language.is_none_or(|l| p.meta.subject() == l)
                    && target.is_none_or(|l| p.meta.target_language() == Some(l)))
                .then_some((p.component.is_some(), id))
            })
            .min()
            .map(|(_, id)| id)
    }
}
impl Window {
    fn new(kind: Kind, rect: Rect, doc: usize, span: Option<Span>) -> Self {
        Self {
            kind,
            notebook: (kind == Notebook).then(NotebookView::default),
            selection: ReferenceSelection::default(),
            browser: (kind == Books).then(Browser::default),
            rect,
            doc,
            span,
            zoom: 0,
            scroll: 0.,
            top: None,
            jump: None,
            linked: false,
            unmatched: false,
            resource: None,
            topic_filter: String::new(),
            topic_hits: None,
            topic: (kind == Grammar).then_some(0),
            last_topic: 0,
            lesson: None,
            no_topic: false,
            history: vec![],
            position: 0,
            limit: 0.,
            reveal: false,
            layout: Layout::default(),
            results: None,
            morphology: false,
        }
    }
    pub fn query(&self) -> &str {
        self.history.get(self.position).map_or("", String::as_str)
    }
    pub fn results(&self) -> &[latin::Match] {
        self.results.as_deref().unwrap_or_default()
    }
    fn search_guide(&mut self, text: &str, docs: &[Document]) {
        self.topic_hits = None;
        self.selection.range = None;
        self.no_topic = false;
        self.topic_filter = text.to_owned();
        self.scroll = 0.;
        if let Some(n) = self.topics(docs).iter().position(|t| {
            !text.is_empty()
                && t.label
                    .trim_start_matches('§')
                    .trim()
                    .eq_ignore_ascii_case(text.trim_start_matches('§').trim())
        }) {
            self.topic_filter.clear();
            self.last_topic = n;
        }
        self.topic = Some(self.last_topic);
    }
    pub(crate) fn lexicon_id(&self, docs: &[Document]) -> Option<usize> {
        if self.kind != Grammar {
            return self.resource;
        }
        let grammar = self.resource.and_then(|i| docs.get(i)?.source.package());
        docs.iter().position(|d| {
            d.source.package().is_some_and(|p| {
                p.lexicon.is_some()
                    && grammar.is_none_or(|g| {
                        g.meta.subject() == p.meta.subject()
                            && g.meta.target_language() == p.meta.target_language()
                    })
            })
        })
    }
    pub fn resolve(&mut self, docs: &[Document]) {
        if self.topic.is_some() && !self.topic_filter.is_empty() && self.topic_hits.is_none() {
            self.topic_hits = Some(crate::study::search(self.topics(docs), &self.topic_filter));
        }
        if matches!(self.kind, Dictionary | Grammar)
            && self.topic.is_none()
            && self.results.is_none()
        {
            let package = self.resource.and_then(|i| docs.get(i)?.source.package());
            let lexicon = self
                .lexicon_id(docs)
                .and_then(|i| docs.get(i)?.source.package()?.lexicon.as_ref());
            self.morphology = lexicon.is_some();
            self.results = Some(if let Some(l) = lexicon {
                l.lookup(self.query())
            } else if let Some(component) = package.and_then(|p| p.component.as_ref()) {
                let mut hits = component.lookup(self.query());
                // If installed, use WORDS only to propose Latin lemmas.
                // Definitions, citations and entry order remain the edition's.
                if hits.is_empty()
                    && component.role == crate::publication::Role::Dictionary
                    && package.is_some_and(|p| p.meta.subject() == "la")
                    && let Some(words) = docs
                        .iter()
                        .find_map(|d| d.source.package()?.lexicon.as_ref())
                {
                    for candidate in words.lookup(&component.normalize(self.query())) {
                        let lemma = candidate.head.split(',').next().unwrap_or_default();
                        for hit in component.lookup(lemma) {
                            if !hits.iter().any(|m| m.origin == hit.origin) {
                                hits.push(hit);
                            }
                        }
                    }
                }
                hits
            } else {
                package
                    .map(|p| p.entries.lookup(self.query()))
                    .unwrap_or_default()
            });
        }
    }
    pub fn topics<'a>(&self, docs: &'a [Document]) -> &'a [crate::study::Topic] {
        self.resource
            .and_then(|i| docs.get(i)?.source.package())
            .map_or(&[], |p| &p.topics)
    }
    fn choose(&mut self, id: Option<usize>) {
        self.selection.range = None;
        self.resource = id;
        self.no_topic = false;
        self.lesson = None;
        self.results = None;
        self.topic = (self.kind == Grammar && id.is_some()).then_some(0);
        self.last_topic = 0;
        self.topic_filter.clear();
        self.topic_hits = None;
        self.scroll = 0.;
    }
    fn visit(&mut self, s: &str) {
        if s.is_empty() || self.query() == s {
            return;
        }
        if self.topic.is_none() {
            self.selection.range = None;
        }
        self.history.truncate(self.position + 1);
        if self.history.len() >= 128 {
            self.history.remove(0);
        }
        self.history.push(s.to_owned());
        self.position = self.history.len() - 1;
        self.results = None;
        if self.topic.is_none() {
            self.scroll = 0.;
        }
    }
    fn constrain(&mut self, [w, h]: [f32; 2]) {
        let [mw, mh] = self.kind.minimum();
        let Rect(x, y, a, b) = self.rect;
        let a = a.clamp(mw, w - 16.);
        let b = b.clamp(mh, h - 53.);
        self.rect = Rect(
            x.clamp(8., (w - a - 8.).max(8.)),
            y.clamp(45., (h - b - 8.).max(45.)),
            a,
            b,
        );
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Raise,
    Move,
    Resize,
    Close,
    Focus,
    Zoom(i32),
    Word(Span),
    ReferenceWord(usize, Span),
    PickNotebook(usize),
    PickChapter(usize),
    NameNotebook(bool),
    NameChapter(bool),
    PageText,
    ChapterMatch(usize, usize),
    OpenCitation(usize, usize),
    QuoteInNotebook,
    SearchNotebook,
    ClearNotebookSearch,
    Open(Kind),
    Duplicate,
    Arrange,
    Login(bool),
    Logout,
    Submissions,
    Submit,
    ConfirmHuman,
    FinishWritten,
    Menu(usize),
    NameDesk(bool),
    DeleteDesk,
    SwitchDesk(usize),
    Locale(usize),
    Copy,
    CopyReference,
    Appearance(Skin),
    Ground(u32),
    CustomGround,
    Guide(Option<usize>),
    TopicSearch,
    SearchCursor(usize),
    SubmitSearch,
    FindTerm(&'static str),
    ClearTopics,
    PickResource(usize),
    FindResources(Resource),
    Category(Resource),
    Language(usize),
    TargetLanguage(usize),
    FormCell(usize, usize, usize),
    NewSlip,
    QuoteSlip,
    ClipTable(usize),
    Extract(usize, Option<usize>),
    MoveSlip(usize),
    ResizeSlip(usize),
    ResizeSlipTop(usize),
    SlipText(usize),
    SlipCitation(usize, usize),
    RemoveSlip(usize),
    KeepSlip,
    CloseSlip(usize),
    File,
    CheckUpdates,
    WhatsNew,
    RefreshNews,
    NewsList(usize),
    NewsLink(usize, Option<usize>),
    Paste,
    Bring(usize),
    Library,
    Shelf(usize),
    BrowseTab(Destination),
    Listing(usize),
    Install(usize),
    Record,
    Volume(u32),
    Contents,
    DismissPicker,
    Home,
    Navigate(i32),
    Refresh,
    AddPackage,
    Author(Option<usize>),
    Translate(usize),
    Study(usize),
    CourseSource(usize),
    CourseTool(usize),
    Parallel(usize, usize),
    Link,
    AlignSection(usize),
    UndoSection,
    BookTab(usize),
    BookField(Field),
    PickLanguage(Field, &'static str),
    BookType(Resource),
    Channel(Distribution),
    ImportRows,
    ConfirmRights,
    Export,
    Passage(usize),
    Review(Stage),
    SaveNext,
    Issues,
    Chapter(usize),
    Read(bool),
    Turn(i32),
    #[cfg(target_os = "ios")]
    LibraryKeyboard,
    ClearFilter,
    History(i32),
    Search,
    Annotate,
    Note(usize),
    NextNote,
    Save,
    Cancel,
    Delete,
    ConfirmDelete,
}
#[derive(Clone, Copy)]
pub struct Hit {
    pub rect: Rect,
    pub window: Option<usize>,
    pub action: Action,
}
#[derive(Serialize, Deserialize)]
pub struct Session {
    #[serde(skip)]
    pub(crate) store: Option<Store>,
    #[serde(skip)]
    pub(crate) busy: bool,
    pub name: String,
    pub(crate) course: Option<String>,
    pub(crate) parked: Vec<workspaces::Workspace>,
    // None while Main is active. The name is editable, so it cannot identify Main.
    pub(crate) parked_main: Option<usize>,
    positions: std::collections::BTreeMap<usize, usize>,
    pub docs: Vec<Document>,
    pub folders: Vec<std::path::PathBuf>,
    #[serde(skip)]
    pub issues: Vec<String>,
    pub windows: Vec<Window>,
    pub lang: usize,
    pub skin: Skin,
    pub scholar_bg: u32,
    pub slips: Vec<Slip>,
    pub(crate) notebooks: Vec<Journal>,
    last_notebook: Option<NotebookView>,
}
impl Session {
    pub fn position(&self, id: usize) -> usize {
        self.windows
            .iter()
            .rev()
            .find(|w| w.kind == Reader && w.doc == id)
            .and_then(|w| w.jump.or(w.top))
            .or_else(|| self.positions.get(&id).copied())
            .unwrap_or(0)
    }

    fn catalog(&mut self, mut catalog: Catalog) {
        let mut tools = vec![];
        for book in &mut catalog.books {
            if let Some(publication) = &mut book.publication {
                tools.append(&mut publication.tools);
            }
        }
        catalog.books.extend(tools);
        self.store = catalog.store;
        self.issues = catalog.errors;
        for doc in &mut self.docs {
            if let Source::Package { data, .. } = &mut doc.source {
                *data = None;
            }
        }
        for book in catalog.books {
            let id = self
                .docs
                .iter()
                .position(|d| matches!(&d.source,Source::Package{key,..} if *key==book.key));
            if let Some(i) = id {
                let doc = &mut self.docs[i];
                doc.title = book.meta.title.clone();
                doc.source = Source::Package {
                    key: book.key.clone(),
                    data: Some(Box::new(book)),
                };
                doc.index();
                doc.restore_corrections();
            } else {
                self.docs.push(Document::package(book));
            }
        }
        self.refresh_views();
        for i in 0..self.parked.len() {
            self.swap_desk(i);
            self.refresh_views();
            self.swap_desk(i);
        }
    }
    fn refresh_views(&mut self) {
        // A package can change glyph widths or alignment without moving a
        // single source byte. Rebuild cached measurements in every open view.
        for w in &mut self.windows {
            if w.kind == Reader
                && self
                    .docs
                    .get(w.doc)
                    .is_some_and(|d| d.source.package().is_some())
            {
                w.layout = Layout::default();
            } else if w.layout.aligned {
                w.layout.width = 0.;
            }
        }
        // Missing packages leave their private annotations dormant until reattached.
        for i in (0..self.windows.len()).rev() {
            let w = &self.windows[i];
            if matches!(w.kind, Dictionary | Grammar) && w.resource.is_none() {
                let k = w.kind;
                let id = self.reference(k);
                self.windows[i].choose(id);
                continue;
            }
            if let Some(id) = w.resource {
                if !self
                    .docs
                    .get(id)
                    .and_then(|d| d.source.package())
                    .is_some_and(|p| w.kind.accepts(p))
                {
                    self.windows.remove(i);
                } else {
                    self.windows[i].results = None;
                    self.windows[i].topic_hits = None;
                }
                continue;
            }
            if w.kind == Reader
                && let Some(doc) = self.docs.get_mut(w.doc)
                && !doc.source.available()
            {
                if let Some(pos) = w.jump.or(w.top) {
                    self.positions.insert(w.doc, pos);
                }
                self.windows.remove(i);
            }
        }
        for w in &mut self.windows {
            if let Some(b) = &mut w.browser {
                let valid = |page: &Page| {
                    page.listing.as_ref().is_none_or(|id| {
                        self.store.as_ref().is_some_and(|store| {
                            store.index.resources.iter().any(|r| r.meta.id == *id)
                        })
                    }) && page.doc.is_none_or(|i| {
                        self.docs.get(i).is_some_and(|d| {
                            d.source.available()
                                && page.chapter.is_none_or(|ch| {
                                    d.source.volume().is_some_and(|v| ch < v.chapters.len())
                                })
                        })
                    })
                };
                b.back.retain(valid);
                b.forward.retain(valid);
                if !valid(&b.current) {
                    b.current = b.current.list();
                }
            }
        }
    }
    pub fn load(bytes: &[u8]) -> Option<Self> {
        Self::load_with(bytes, Catalog::discover)
    }
    pub(crate) fn load_with(
        bytes: &[u8],
        discover: impl FnOnce(&[std::path::PathBuf]) -> Catalog,
    ) -> Option<Self> {
        let mut s: Self = serde_json::from_slice(bytes).ok()?;
        if s.notebooks
            .iter()
            .any(|b| b.chapters.is_empty() || b.chapters.iter().any(|ch| !ch.valid()))
            || s.lang >= 3
        {
            return None;
        }
        for doc in &mut s.docs {
            if let Source::Draft { manuscript, data } = &mut doc.source {
                *data = Some(Box::new(manuscript.render(true).ok()?));
                doc.index();
            }
        }
        let catalog = discover(&s.folders);
        s.catalog(catalog);
        for doc in &mut s.docs {
            if !doc.source.available() {
                continue;
            }
            if matches!(doc.source, Source::Imported { .. }) {
                doc.index();
            }
            if doc.notes.iter().any(|a| !doc.valid(a.span)) {
                return None;
            }
        }
        s.validate_desks()?;
        Some(s)
    }
    fn validate_views(&self) -> Option<()> {
        let s = self;
        if s.last_notebook.as_ref().is_some_and(|v| {
            s.notebooks
                .get(v.book)
                .and_then(|b| b.chapters.get(v.chapter))
                .is_none_or(|c| !v.valid(c))
        }) || s.scholar_bg > 0xffffff
            || s.slips.iter().any(|v| {
                !v.page.valid()
                    || !v.view.valid(&v.page)
                    || !v.view.filter.is_empty()
                    || v.rect.2 < 168.
                    || v.rect.3 < 40.
                    || v.table
                        .as_ref()
                        .is_some_and(|cells| !matches!(cells.len(), 6 | 12))
                    || v.scroll < 0.
            })
        {
            return None;
        }
        for w in &s.windows {
            if (w.kind == Notebook) != w.notebook.is_some()
                || w.notebook.as_ref().is_some_and(|v| {
                    s.notebooks
                        .get(v.book)
                        .and_then(|b| b.chapters.get(v.chapter))
                        .is_none_or(|c| !v.valid(c))
                })
            {
                return None;
            }
            if w.resource.is_some() && !matches!(w.kind, Dictionary | Grammar) {
                return None;
            }
            if w.kind == Reader {
                let doc = s.docs.get(w.doc)?;
                if [w.top, w.jump]
                    .into_iter()
                    .flatten()
                    .any(|n| !doc.source.text().is_char_boundary(n))
                    || w.span.is_some_and(|r| !doc.valid(r))
                {
                    return None;
                }
            }
            if w.browser.as_ref().is_some_and(|b| {
                b.back
                    .iter()
                    .chain(&b.forward)
                    .chain([&b.current])
                    .any(|p| p.scroll < 0.)
            }) || (w.kind == Books) != w.browser.is_some()
                || w.last_topic >= w.topics(&s.docs).len().max(1)
                || w.topic
                    .is_some_and(|n| w.kind != Grammar || n >= w.topics(&s.docs).len())
                || w.scroll < 0.
                || !(-3..=8).contains(&w.zoom)
                || w.position >= w.history.len().max(1)
            {
                return None;
            }
        }
        Some(())
    }
    pub fn save(&self) -> serde_json::Result<Vec<u8>> {
        serde_json::to_vec(self)
    }
}

#[derive(Clone, Copy)]
pub enum Edit {
    Note(usize, Span),
    Search(usize),
    TopicSearch(usize),
    Message,
    Background,
    Field(Field),
    Passage(usize, usize, Stage),
    DeskName(bool),
    DeleteDesk,
    NotebookName(bool),
    ChapterName(bool),
    NotebookSearch(usize),
}
pub struct Editor {
    pub purpose: Edit,
    pub text: String,
    pub cursor: usize,
    pub selected_all: bool,
    pub confirm: bool,
    pub invalid: bool,
    pub preedit: String,
}
impl Editor {
    pub(crate) fn search_window(&self) -> Option<usize> {
        match self.purpose {
            Edit::Search(i) | Edit::TopicSearch(i) | Edit::NotebookSearch(i) => Some(i),
            _ => None,
        }
    }

    fn new(purpose: Edit, text: String) -> Self {
        Self {
            purpose,
            cursor: text.len(),
            selected_all: false,
            text,
            confirm: false,
            invalid: false,
            preedit: String::new(),
        }
    }
    fn remove_selection(&mut self) -> bool {
        if std::mem::take(&mut self.selected_all) {
            self.text.clear();
            self.cursor = 0;
            return true;
        }
        false
    }
    pub fn insert(&mut self, s: &str) {
        self.remove_selection();
        let s = s.replace(['\r', '\n', '\t'], " ");
        self.text.insert_str(self.cursor, &s);
        self.cursor += s.len();
        self.preedit.clear();
        self.confirm = false
    }
    pub fn left(&mut self) {
        if std::mem::take(&mut self.selected_all) {
            self.cursor = 0;
            return;
        }
        self.cursor = self.text[..self.cursor]
            .grapheme_indices(true)
            .next_back()
            .map_or(0, |(i, _)| i)
    }
    pub fn right(&mut self) {
        if std::mem::take(&mut self.selected_all) {
            self.cursor = self.text.len();
            return;
        }
        self.cursor += self.text[self.cursor..]
            .graphemes(true)
            .next()
            .map_or(0, |s| s.len())
    }
    pub fn backspace(&mut self) {
        if self.remove_selection() {
            return;
        }
        let end = self.cursor;
        self.left();
        self.text.drain(self.cursor..end);
    }
    pub fn delete(&mut self) {
        if self.remove_selection() {
            return;
        }
        let start = self.cursor;
        self.right();
        self.text.drain(start..self.cursor);
        self.cursor = start
    }
}

#[derive(Default)]
pub struct Picker {
    pub book: u32,
    pub scroll: f32,
    pub limit: f32,
}

pub struct Desk {
    pub(crate) news: news::Bulletin,
    pub(crate) account: Account,
    pub language_search: String,
    download: Option<std::thread::JoinHandle<anyhow::Result<Catalog>>>,
    pub picker: Option<Picker>,
    pub form: Option<Form>,
    pub show_help: bool,
    pub session: Session,
    pub size: [f32; 2],
    pub focus: bool,
    pub menu: Option<usize>,
    pub menu_offset: f32,
    pub(crate) menu_limit: f32,
    pub pointer: [f32; 2],
    pub hits: Vec<Hit>,
    pub editor: Option<Editor>,
    pub(crate) marker: Option<MarkerDrag>,
    pub(crate) active_slip: Option<usize>,
    pub(crate) confirm_slip: Option<usize>,
    pub(crate) clipping: Option<Slip>,
    excerpt: Option<Quote>,
    pending_lookup: Option<Action>,
    drag: Option<(Action, [f32; 2], Rect)>,
}

fn layout(kind: Kind, [w, h]: [f32; 2]) -> Rect {
    let room = h - 37.;
    let gap = (w * 0.026).min(38.);
    let margin = (w * 0.025).min(40.);
    let right = (w * 0.385).max(335.);
    let left = w - 2. * margin - gap - right;
    let x = w - margin - right;
    match kind {
        Notebook => {
            let width = (left * 0.86).clamp(380., 632.);
            let height = (room * 0.49).clamp(265., 460.);
            Rect(margin + 18., h - height - 52., width, height)
        }
        News => {
            let width = (w - 40.).clamp(340., 570.);
            let height = (room - 54.).clamp(230., 540.);
            Rect((w - width) / 2., 37. + (room - height) / 2., width, height)
        }
        Books => {
            let width = right.max(348.);
            Rect((w - width) / 2., 55., width, room - 41.)
        }
        Reader => Rect(
            margin,
            37. + room * 0.052,
            left,
            (room * 0.7).min(room * 0.948 - 195.),
        ),
        Dictionary => Rect(x, 37. + room * 0.034, right, (room * 0.352).max(225.)),
        Grammar => Rect(x + 5., 37. + room * 0.47, right - 5., room * 0.475),
    }
}
impl Desk {
    pub fn fresh(size: [f32; 2], catalog: Catalog) -> Session {
        let mut session = Session {
            store: None,
            busy: false,
            name: "Main".into(),
            course: None,
            parked: vec![],
            parked_main: None,
            positions: Default::default(),
            docs: vec![],
            folders: vec![],
            issues: vec![],
            windows: vec![],
            lang: 0,
            skin: Skin::default(),
            scholar_bg: WARM,
            slips: vec![],
            notebooks: vec![],
            last_notebook: None,
        };
        session.catalog(catalog);
        if let Some((id, doc)) = session.docs.iter().enumerate().find(|(_, d)| {
            !d.source
                .package()
                .is_some_and(|p| Dictionary.accepts(p) || Grammar.accepts(p))
        }) {
            let span = doc.words.first().copied();
            for kind in [Reader, Grammar, Dictionary] {
                let mut w = Window::new(
                    kind,
                    layout(kind, size),
                    id,
                    if kind == Reader { span } else { None },
                );
                if kind != Reader {
                    w.choose(session.reference(kind));
                }
                if kind != Reader
                    && let Some(span) = span
                {
                    w.visit(doc.slice(span))
                }
                session.windows.push(w);
            }
        } else {
            let mut library = Window::new(Books, layout(Books, size), 0, None);
            library.browser.as_mut().unwrap().current = session.home_page();
            if session.store.is_some() {
                let w = (size[0] - 48.).min(570.);
                let h = (size[1] - 86.).min(600.);
                library.rect = Rect((size[0] - w) / 2., (size[1] - h + 37.) / 2., w, h);
            }
            session.windows.push(library);
        }
        session
    }
    pub fn new(size: [f32; 2], previous: Option<Session>) -> Self {
        let session = previous.unwrap_or_else(|| Self::fresh(size, Catalog::discover(&[])));
        let mut news = news::Bulletin::new(session.store.as_ref().is_some_and(Store::remote));
        if session.windows.iter().any(|w| w.kind == News)
            && session.store.as_ref().is_some_and(Store::remote)
        {
            news.refresh();
        }
        let mut d = Self {
            news,
            session,
            download: None,
            account: Account::default(),
            language_search: String::new(),
            size,
            focus: false,
            menu: None,
            picker: None,
            form: None,
            show_help: false,
            menu_offset: 0.,
            menu_limit: 0.,
            pointer: [-1.; 2],
            hits: vec![],
            editor: None,
            marker: None,
            active_slip: None,
            confirm_slip: None,
            clipping: None,
            excerpt: None,
            pending_lookup: None,
            drag: None,
        };
        d.resize(size);
        if d.session.store.as_ref().is_some_and(Store::remote) {
            d.refresh();
        }
        d
    }
    pub fn resize(&mut self, size: [f32; 2]) {
        self.marker = None;
        self.size = size;
        for win in &mut self.session.windows {
            win.constrain(size);
            if win.kind == Notebook {
                win.reveal = true;
            }
        }
        for slip in &mut self.session.slips {
            slip.fit(size);
        }
    }
    pub fn hit(&self) -> Option<Hit> {
        self.hits
            .iter()
            .rev()
            .find(|h| h.rect.contains(self.pointer))
            .copied()
    }
    pub fn pointer_action(&self) -> Option<Action> {
        self.drag
            .map(|(a, _, _)| a)
            .or_else(|| self.hit().map(|h| h.action))
    }
    pub fn motion(&mut self, p: [f32; 2]) -> bool {
        let old = self.hit().map(|h| (h.window, h.action));
        self.pointer = p;
        if let Some(marker) = &mut self.marker {
            marker.moved |= (p[0] - marker.origin[0]).hypot(p[1] - marker.origin[1]) >= 4.;
            return true;
        }
        if self.excerpt.is_some() {
            return true;
        }
        if let Some((action, [ox, oy], Rect(x, y, w, h))) = self.drag {
            if matches!(action, Action::ClipTable(_)) {
                if let Some(note) = &mut self.clipping {
                    note.rect.0 = p[0] - 18.;
                    note.rect.1 = p[1] - 8.;
                    note.fit(self.size);
                }
            } else if let Action::SlipText(i) = action {
                if let Some(note) = self.session.slips.get_mut(i)
                    && let Some(at) = note.view.point(p)
                {
                    note.view.place(at, true);
                    note.reveal = true;
                }
            } else if action == Action::PageText {
                if let Some(w) = self.session.windows.last_mut()
                    && let Some(v) = &mut w.notebook
                    && let Some(at) = v.point(p)
                {
                    v.place(at, true);
                    w.reveal = true;
                }
            } else if let Action::MoveSlip(i) = action {
                let v = &mut self.session.slips[i];
                v.rect.0 = x + p[0] - ox;
                v.rect.1 = y + p[1] - oy;
                v.fit(self.size);
            } else if let Action::ResizeSlip(i) = action {
                let v = &mut self.session.slips[i];
                v.rect = Rect(x, y, w + p[0] - ox, h + p[1] - oy);
                v.constrain_size(self.size[0] - x - 8., self.size[1] - y - 8.);
            } else if let Action::ResizeSlipTop(i) = action {
                // New notes start near the bottom. Let the top edge grow upward.
                let v = &mut self.session.slips[i];
                v.rect.3 = h + oy - p[1];
                v.constrain_size(w, y + h - 45.);
                v.rect.1 = y + h - v.rect.3;
            } else if let Action::ReferenceWord(index, from) = action {
                if let Some(Hit {
                    action: Action::ReferenceWord(other, to),
                    window,
                    ..
                }) = self.reference_hit()
                    && index == other
                    && window == self.session.windows.len().checked_sub(1)
                {
                    self.session.windows.last_mut().unwrap().selection.range =
                        Some((index, from.through(to)));
                }
            } else if let Action::Word(from) = action {
                if let Some(Hit {
                    action: Action::Word(to),
                    window,
                    ..
                }) = self.hit()
                    && window == self.session.windows.len().checked_sub(1)
                {
                    self.session.windows.last_mut().unwrap().span = Some(from.through(to));
                }
            } else {
                let dx = p[0] - ox;
                let dy = p[1] - oy;
                let win = self.session.windows.last_mut().unwrap();
                if action == Action::Move {
                    win.rect = Rect(x + dx, y + dy, w, h)
                } else {
                    win.rect = Rect(
                        x,
                        y,
                        (w + dx).min(self.size[0] - x - 8.),
                        (h + dy).min(self.size[1] - y - 8.),
                    )
                }
                win.constrain(self.size);
                if win.kind == Notebook && action == Action::Resize {
                    win.reveal = true;
                }
            }
            return true;
        }
        old != self.hit().map(|h| (h.window, h.action))
    }
    pub fn dragging_table(&self) -> bool {
        self.clipping.is_some()
            && self.drag.is_some_and(|(_, [x, y], _)| {
                (self.pointer[0] - x).hypot(self.pointer[1] - y) >= 4.
            })
    }
    pub fn release(&mut self) {
        if self.clipping.is_some() {
            let dragged = self.dragging_table();
            let notebook = self.drop_notebook();
            let mut note = self.clipping.take().unwrap();
            self.cancel_drag();
            if let Some(i) = notebook {
                let quote = note
                    .page
                    .quotes
                    .pop()
                    .expect("A clipping carries one source block");
                self.drop_in_chapter(i, quote);
            } else if !dragged {
                self.add_slip(note);
            } else if Rect(0., 37., self.size[0], self.size[1] - 37.).contains(self.pointer) {
                self.focus = false;
                self.session.slips.push(note);
            }
            self.hits.clear();
            return;
        }
        let pending = self.pending_lookup.take();
        if let Some((action, [x, y], _)) = self.drag
            && (self.pointer[0] - x).hypot(self.pointer[1] - y) < 4.
        {
            if let Some(link) = pending {
                self.lookup_link(link);
            } else if self.excerpt.is_some()
                && let Some(w) = self.session.windows.last_mut()
            {
                match action {
                    Action::Word(span) => {
                        w.span = Some(span);
                        self.follow();
                    }
                    Action::ReferenceWord(i, span) => w.selection.range = Some((i, span)),
                    _ => {}
                }
            }
        }
        self.finish_excerpt();
        self.drag = None;
        if let Some(marker) = self.marker.take() {
            self.finish_marker(marker);
        }
    }
    pub fn cancel_drag(&mut self) {
        self.clipping = None;
        self.excerpt = None;
        self.pending_lookup = None;
        self.drag = None;
        self.marker = None;
    }
    pub fn scroll(&mut self, dy: f32) {
        self.scroll_by(dy);
    }
    pub(crate) fn scroll_by(&mut self, dy: f32) -> bool {
        let advance = |offset: &mut f32, limit: f32| {
            let old = *offset;
            *offset = (old + dy).clamp(0., limit);
            old != *offset
        };
        if let Some(p) = &mut self.picker {
            return advance(&mut p.scroll, p.limit);
        }
        if self.menu.is_some() {
            return advance(&mut self.menu_offset, self.menu_limit);
        }
        if self
            .editor
            .as_ref()
            .is_some_and(|e| e.search_window().is_none())
        {
            return false;
        }
        if let Some(Hit {
            action:
                Action::MoveSlip(i)
                | Action::ResizeSlip(i)
                | Action::ResizeSlipTop(i)
                | Action::SlipText(i)
                | Action::SlipCitation(i, _),
            ..
        }) = self.hit()
        {
            let v = &mut self.session.slips[i];
            return advance(&mut v.scroll, v.limit);
        }
        if let Some(i) = self.hit().and_then(|hit| hit.window)
            && let Some(win) = self.session.windows.get_mut(i)
        {
            let scroll = if let Some(b) = &mut win.browser {
                &mut b.current.scroll
            } else {
                &mut win.scroll
            };
            let changed = advance(scroll, win.limit);
            if let Some(peer) = win.layout.peer {
                let scroll = win.scroll;
                if let Some(other) = self
                    .session
                    .windows
                    .iter_mut()
                    .find(|w| w.doc == peer && w.layout.peer.is_some())
                {
                    other.scroll = scroll.min(other.limit);
                    other.jump = None;
                }
            } else if win.linked && win.kind == Reader {
                let pos = win
                    .layout
                    .items
                    .partition_point(|(_, r, _)| r.1 + r.3 < win.scroll);
                if let Some((span, _, _)) = win.layout.items.get(pos) {
                    let start = span.start;
                    self.sync_readers(i, start);
                }
            }
            return changed;
        }
        false
    }
    pub fn reader(&self) -> Option<usize> {
        self.session.windows.iter().rposition(|w| w.kind == Reader)
    }
    pub fn selected_text(&self) -> &str {
        let Some(i) = self.reader() else { return "" };
        let w = &self.session.windows[i];
        w.span.map_or("", |s| self.session.docs[w.doc].slice(s))
    }
    pub fn citation(&self) -> Option<String> {
        let w = &self.session.windows[self.reader()?];
        Some(self.session.docs[w.doc].citation(w.span?))
    }
    fn follow(&mut self) {
        let s = self.selected_text().to_owned();
        if s.contains(char::is_whitespace) {
            return;
        }
        for w in &mut self.session.windows {
            if matches!(w.kind, Dictionary | Grammar) {
                w.visit(&s)
            }
        }
    }
    pub fn step(&mut self, d: i32) {
        let Some(i) = self.reader() else { return };
        let w = &mut self.session.windows[i];
        let words = &self.session.docs[w.doc].words;
        if words.is_empty() {
            return;
        }
        let current = w
            .span
            .map(|s| words.partition_point(|p| p.start < s.start) as i32)
            .unwrap_or(-1);
        let n = (current + d).rem_euclid(words.len() as i32) as usize;
        w.span = Some(words[n]);
        w.reveal = true;
        let start = words[n].start;
        if w.layout.peer.is_none() {
            self.sync_readers(i, start);
        }
        self.follow()
    }
    pub fn escape(&mut self) {
        if self.clipping.is_some() {
            self.cancel_drag();
            return;
        }
        if self.confirm_slip.take().is_some() {
            self.hits.clear();
            return;
        }
        if self.active_slip.take().is_some() {
            self.cancel_drag();
            self.hits.clear();
            return;
        }
        if self.marker.take().is_some() {
            return;
        }
        self.form = None;
        self.hits.clear();
        if self.picker.take().is_some() {
            self.hits.clear();
            return;
        }
        if self.editor.is_none()
            && self.menu.is_none()
            && let Some(w) = self.session.windows.last_mut()
            && let Some(v) = &mut w.notebook
            && !v.filter.is_empty()
        {
            v.filter.clear();
            w.reveal = true;
            return;
        }
        if self.browsing()
            && !self.focus
            && let Some(b) = self.browser()
        {
            if !b.current.filter.is_empty() {
                b.current = b.current.list()
            } else {
                b.navigate(-1);
            }
            self.hits.clear();
            return;
        }
        if self.editor.take().is_none() && self.menu.take().is_none() {
            self.focus = false
        }
        self.cancel_drag()
    }
    pub fn message(&mut self, text: String) {
        self.editor = Some(Editor::new(Edit::Message, text))
    }
    pub fn browsing(&self) -> bool {
        self.active_slip.is_none()
            && self.confirm_slip.is_none()
            && self.editor.is_none()
            && self.menu.is_none()
            && self.session.windows.last().is_some_and(|w| w.kind == Books)
    }
    pub fn browse(&mut self) {
        self.active_slip = None;
        self.picker = None;
        self.menu = None;
        self.focus = false;
        self.cancel_drag();
        if let Some(i) = self.session.windows.iter().rposition(|w| w.kind == Books) {
            self.raise(i);
            let library = self.session.windows.last_mut().unwrap();
            library.rect.0 = (self.size[0] - library.rect.2) / 2.;
        } else {
            self.open(Books, 0, None);
        }
        self.hits.clear();
    }
    fn browser(&mut self) -> Option<&mut Browser> {
        self.session.windows.last_mut()?.browser.as_mut()
    }
    fn visit(&mut self, page: Page) {
        if let Some(b) = self.browser() {
            b.visit(page);
        }
    }
    pub fn filter_library(&mut self, input: &str) {
        let Some(b) = self.browser() else { return };
        if b.current.doc.is_some() || b.current.listing.is_some() {
            b.visit(b.current.list())
        }
        if input.is_empty() {
            b.current.filter.pop();
        } else if b.current.filter.len() < 128 {
            b.current.filter.push_str(input)
        }
        b.current.scroll = 0.;
        self.hits.clear();
    }
    pub fn library_home(&mut self) {
        self.visit(self.session.home_page());
        self.hits.clear();
    }
    pub fn navigate(&mut self, delta: i32) {
        if let Some(b) = self.browser() {
            b.navigate(delta);
        }
        self.hits.clear();
    }
    pub fn read_library(&mut self, new_view: bool) {
        let Some(b) = self.session.windows.last().and_then(|w| w.browser.as_ref()) else {
            return;
        };
        if b.current.destination != Destination::Mine {
            if let Some(store) = &self.session.store {
                let i = if let Some(id) = &b.current.listing {
                    store.index.resources.iter().position(|r| r.meta.id == *id)
                } else {
                    b.current.results(store).first().map(|row| row.target)
                };
                if let Some(i) = i {
                    let id = &store.index.resources[i].meta.id;
                    if b.current.listing.is_some()
                        && let Some(doc) = self.session.installed_doc(id)
                    {
                        self.local_detail(doc);
                    } else {
                        self.listing(i)
                    }
                }
            }
            return;
        }
        let Some(id) = b
            .current
            .doc
            .or_else(|| b.rows(&self.session.docs).first().map(|row| row.target))
        else {
            return;
        };
        let chapter = b.current.chapter;
        self.browser().unwrap().current.chapter = None;
        if let Some(kind) = self.session.docs[id]
            .source
            .package()
            .filter(|p| Dictionary.accepts(p) || Grammar.accepts(p))
            .map(|p| p.meta.kind)
        {
            if !new_view
                && let Some(i) = self
                    .session
                    .windows
                    .iter()
                    .rposition(|w| w.resource == Some(id))
            {
                self.raise(i);
                return;
            }
            self.open(
                if kind == Resource::Dictionary {
                    Dictionary
                } else {
                    Grammar
                },
                id,
                None,
            );
            self.session.windows.last_mut().unwrap().choose(Some(id));
            return;
        }
        let pos = self.session.position(id);
        self.focus = false;
        self.hits.clear();
        if !new_view
            && let Some(i) = self
                .session
                .windows
                .iter()
                .rposition(|w| w.kind == Reader && w.doc == id)
        {
            self.raise(i)
        } else {
            self.open(Reader, id, None);
            self.session.windows.last_mut().unwrap().jump = Some(pos);
        }
        if let Some(ch) = chapter {
            self.jump_to(ch);
        }
    }
    pub fn refresh(&mut self) {
        if self.session.store.is_some() {
            self.start_download(Change::Refresh);
        } else {
            self.apply_catalog(Catalog::discover(&self.session.folders));
        }
    }
    pub fn apply_catalog(&mut self, catalog: Catalog) {
        self.picker = None;
        self.cancel_drag();
        self.hits.clear();
        self.session.catalog(catalog);
        if self.session.windows.is_empty() {
            self.browse();
        }
    }
    pub fn add_package(&mut self, dir: std::path::PathBuf) {
        if self.downloading() {
            self.message("Please finish the current Library transfer first.".into());
            return;
        }
        let key = match crate::packages::Package::load(&dir) {
            Ok(book) => book.key,
            Err(e) => {
                self.message(format!("Cannot open package. {e:#}"));
                return;
            }
        };
        let mut dirs = self.session.folders.clone();
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
        let catalog = Catalog::discover(&dirs);
        if let Some(error) = catalog
            .errors
            .iter()
            .find(|e| !self.session.issues.contains(e))
        {
            self.message(error.clone());
            return;
        }
        self.session.folders = dirs;
        self.apply_catalog(catalog);
        self.browse();
        let doc = self
            .session
            .docs
            .iter()
            .position(|d| d.source.package().is_some_and(|p| p.key == key));
        if let Some(id) = doc {
            self.local_detail(id);
        }
    }
    fn local_detail(&mut self, id: usize) {
        let category = self.session.docs[id]
            .source
            .package()
            .map(|p| p.meta.kind.section());
        if let Some(b) = self.browser() {
            b.visit(Page {
                doc: Some(id),
                destination: Destination::Mine,
                category,
                ..b.current.list()
            });
        }
    }
    fn jump_to(&mut self, chapter: usize) {
        let Some(w) = self.session.windows.last_mut() else {
            return;
        };
        let doc = &self.session.docs[w.doc];
        let Some(c) = doc.source.volume().and_then(|v| v.chapters.get(chapter)) else {
            return;
        };
        w.jump = Some(c.start);
        w.reveal = false;
        w.span = if doc
            .source
            .package()
            .is_some_and(|p| p.publication.is_some())
        {
            None
        } else {
            doc.words
                .get(doc.words.partition_point(|word| word.start < c.start))
                .copied()
        };
        let start = c.start;
        self.sync_readers(self.session.windows.len() - 1, start);
        self.follow();
    }
    pub fn turn_chapter(&mut self, direction: i32) {
        let Some(i) = self.reader() else { return };
        let w = &self.session.windows[i];
        if let Some(v) = self.session.docs[w.doc].source.volume() {
            let n = v.chapter_at(w.jump.or(w.top).unwrap_or(0));
            if let Some(ch) = n
                .checked_add_signed(direction as isize)
                .filter(|&x| x < v.chapters.len())
            {
                self.raise(i);
                self.jump_to(ch);
            }
        }
    }

    pub fn import(&mut self, title: String, text: String) {
        if text.trim().is_empty() || text.contains('\0') {
            self.message("Choose a nonempty UTF-8 text file.".into());
            return;
        }
        let docs = &mut self.session.docs;
        let id = docs
            .iter()
            .position(|d| {
                matches!(d.source, Source::Imported { .. })
                    && d.title == title
                    && d.source.text() == text
            })
            .unwrap_or_else(|| {
                docs.push(Document::new(title, text));
                docs.len() - 1
            });
        self.open(Reader, id, None)
    }
    fn open(&mut self, k: Kind, doc: usize, source: Option<usize>) {
        self.active_slip = None;
        self.focus = false;
        let mut w = Window::new(k, layout(k, self.size), doc, None);
        if k == Notebook && self.session.notebooks.is_empty() {
            let title = ["Notebook", "Notizbuch", "Commentāriī"][self.session.lang];
            self.session
                .notebooks
                .push(Journal::new(title, self.session.lang));
        }
        if k == Notebook
            && let Some(view) = &self.session.last_notebook
        {
            w.notebook = Some(view.clone());
        }
        if let Some(browser) = &mut w.browser {
            browser.current = self.session.home_page();
        }
        if matches!(k, Dictionary | Grammar) {
            w.choose(self.session.reference(k));
        }
        if let Some(idx) = source {
            let from = &self.session.windows[idx];
            w.rect = from.rect;
            w.span = from.span;
            w.top = from.top;
            w.jump = from.jump;
            w.zoom = from.zoom;
            w.resource = from.resource;
            w.topic = from.topic;
            w.lesson = from.lesson;
            w.no_topic = from.no_topic;
            w.last_topic = from.last_topic;
            w.topic_filter.clone_from(&from.topic_filter);

            if k == Notebook {
                w.notebook.clone_from(&from.notebook);
            } else if k == Books {
                w.browser = from.browser.clone();
            } else if k != Reader {
                w.visit(from.query());
            }
            w.scroll = from.scroll;
        } else if matches!(k, Dictionary | Grammar)
            && !self.selected_text().contains(char::is_whitespace)
        {
            w.visit(self.selected_text())
        }
        let n = self.session.windows.iter().filter(|v| v.kind == k).count() % 6;
        if k == Books && source.is_some() {
            w.rect.0 = (self.size[0] - w.rect.2) / 2.;
        } else if k != Books {
            w.rect.0 += n as f32 * 28.;
        }
        w.rect.1 += n as f32 * 25.;
        w.constrain(self.size);
        self.session.windows.push(w);
    }
    pub fn annotate(&mut self) {
        if let Some(i) = self.reader() {
            let w = &self.session.windows[i];
            if let Some(span) = w.span {
                let doc = &self.session.docs[w.doc];
                let text = doc
                    .note(span)
                    .map(|j| doc.notes[j].text.clone())
                    .unwrap_or_default();
                self.editor = Some(Editor::new(Edit::Note(w.doc, span), text));
                return;
            }
        }
        self.message("Select a word or drag across a passage first.".into())
    }
    pub fn commit(&mut self, delete: bool) {
        if self.form.is_some() {
            self.save_book();
            return;
        }
        let Some(edit) = self.editor.take() else {
            return;
        };
        let text = edit.text.trim();
        match edit.purpose {
            Edit::DeskName(new) => self.name_desk(new, text),
            Edit::DeleteDesk => {
                if delete && let Some(main) = self.session.parked_main {
                    self.switch_desk(main);
                    self.session.parked.remove(main);
                }
            }
            Edit::NotebookName(_) | Edit::ChapterName(_) | Edit::NotebookSearch(_) => {
                self.commit_notebook(edit.purpose, text)
            }
            Edit::Note(doc, span) => {
                if !text.is_empty() || delete {
                    self.session.docs[doc].annotate(
                        span,
                        if delete {
                            String::new()
                        } else {
                            text.to_string()
                        },
                    )
                }
            }
            Edit::TopicSearch(i) => self.session.windows[i].search_guide(text, &self.session.docs),
            Edit::Search(i) => {
                if !text.is_empty() {
                    let w = &mut self.session.windows[i];
                    w.topic = None;
                    w.visit(text);
                    w.scroll = 0.;
                }
            }
            Edit::Background => {
                let code = text.strip_prefix('#').unwrap_or(text);
                if code.len() == 6 && code.bytes().all(|b| b.is_ascii_hexdigit()) {
                    self.session.scholar_bg = u32::from_str_radix(code, 16).unwrap();
                    self.session.skin = Skin::Scholar
                } else {
                    self.editor = Some(Editor {
                        invalid: true,
                        ..edit
                    })
                }
            }
            Edit::Passage(doc, n, stage) => self.save_passage(doc, n, stage, edit),
            Edit::Field(_) | Edit::Message => {}
        }
    }
    fn raise_slip(&mut self, i: usize) -> usize {
        let slip = self.session.slips.remove(i);
        let front = self.session.slips.len();
        self.session.slips.push(slip);
        front
    }
    fn add_slip(&mut self, mut slip: Slip) {
        self.focus = false;
        // Leave the citation accessible and put successive notes beside one another.
        let [width, height] = self.size;
        let mut x = 24.;
        let mut y = height - slip.rect.3 - 44.;
        while let Some(other) = self.session.slips.iter().map(|s| s.rect).find(|r| {
            x < r.0 + r.2 + 12.
                && x + slip.rect.2 + 12. > r.0
                && y < r.1 + r.3 + 12.
                && y + slip.rect.3 + 12. > r.1
        }) {
            x = other.0 + other.2 + 12.;
            if x + slip.rect.2 > width - 8. {
                // A crowded Desk can still accept a staggered stack.
                let n = self.session.slips.len() as f32;
                x = 24. + (n * 38.) % (width - 310.).max(1.);
                y -= (n * 27.) % 140.;
                break;
            }
        }
        slip.rect.0 = x;
        slip.rect.1 = y;
        slip.fit(self.size);
        self.session.slips.push(slip);
    }
    fn extract(&mut self, index: usize, verb: Option<usize>) {
        let Some(w) = self.session.windows.last() else {
            return;
        };
        if let Some(n) = w.topic {
            if !w.topic_filter.is_empty() {
                return;
            }
            if let Some(topic) = w.topics(&self.session.docs).get(n) {
                let title = &self.session.docs[w.resource.unwrap()].title;
                let mut v = Slip::new(format!(
                    "{} · {} · {}\n{}",
                    title, topic.label, topic.title, topic.body
                ));
                v.rect.2 = 302.;
                v.rect.3 = 158. + Slip::HEADER;
                self.add_slip(v);
            }
        } else if let Some(m) = w.results().get(index) {
            let mut v = if w.kind == Grammar {
                Slip::forms(m, w.query(), verb)
            } else {
                Slip::new(format!("{}  ·  {}", m.head, m.definition))
            };
            v.query = w.query().to_owned();
            self.add_slip(v)
        }
    }
    fn raise(&mut self, i: usize) {
        let changing_reader = self.session.windows[i].kind == Reader && self.reader() != Some(i);
        let w = self.session.windows.remove(i);
        self.session.windows.push(w);
        if changing_reader {
            self.follow()
        }
    }
    fn reference_hit(&self) -> Option<Hit> {
        self.hits
            .iter()
            .rev()
            .find(|h| {
                matches!(h.action, Action::ReferenceWord(..)) && h.rect.contains(self.pointer)
            })
            .copied()
    }
    fn lookup_link(&mut self, action: Action) -> Option<()> {
        use Action::*;
        let s = &mut self.session;
        match action {
            FindTerm(term) => s.windows.last_mut()?.search_guide(term, &s.docs),
            FormCell(i, table, cell) => {
                let w = s.windows.last_mut()?;
                let m = w.results().get(i)?;
                let form = if table == 0 {
                    m.forms.as_ref()?.get(cell)?
                } else {
                    m.verbs.get(table - 1)?.1.get(cell)?
                }
                .clone();
                if !form.is_empty() {
                    w.visit(&form);
                }
            }
            _ => return None,
        }
        Some(())
    }
    pub fn click(&mut self) -> Option<Action> {
        use Action::*;
        let hit = self.hit();
        self.active_slip = None;
        let confirmation = self.confirm_slip.take();
        // A search never traps the pointer. The first click outside still reaches its target.
        if let Some(e) = self.editor.as_mut()
            && let Some(i) = e.search_window()
        {
            match hit.filter(|h| h.window == Some(i)).map(|h| h.action) {
                Some(SearchCursor(pos)) => {
                    if e.preedit.is_empty() && e.text.is_char_boundary(pos) {
                        e.selected_all = false;
                        e.cursor = pos;
                    }
                    return None;
                }
                Some(SubmitSearch) => {
                    if e.preedit.is_empty() {
                        self.commit(false);
                        self.hits.clear();
                    }
                    return None;
                }
                _ => self.editor = None,
            }
        }
        self.menu = None;
        let mut hit = hit?;
        // A linked grammar term or a table cell can start a selection too.
        // Follow it only on a click, once we know this was not a drag.
        if matches!(hit.action, FindTerm(_) | FormCell(..))
            && let Some(word) = self.reference_hit().filter(|h| h.window == hit.window)
        {
            self.pending_lookup = Some(hit.action);
            hit = word;
        }
        if let Some(i) = hit.window {
            self.raise(i)
        }
        // Rebind the visible word targets immediately, even before the first drag redraw.
        self.excerpt = self.previous_excerpt(hit.action);
        if matches!(hit.action, Word(_) | ReferenceWord(..) | AlignSection(_)) {
            self.hits.retain(|h| h.window == hit.window);
            for h in &mut self.hits {
                h.window = self.session.windows.len().checked_sub(1)
            }
        } else {
            self.hits.clear()
        }
        if self.form.is_some() {
            return self.form_click(hit.action);
        }
        if self.excerpt.is_some() {
            self.drag = Some((hit.action, self.pointer, self.session.windows.last()?.rect));
            return None;
        }
        let s = &mut self.session;
        match hit.action {
            QuoteInNotebook => self.quote_in_notebook(),
            PickNotebook(_) | PickChapter(_) | NameNotebook(_) | NameChapter(_) | PageText
            | ChapterMatch(..) | OpenCitation(..) | SearchNotebook | ClearNotebookSearch => {
                self.notebook_action(hit.action)
            }
            Author(id) => self.author(id, false),
            Translate(id) => self.author(Some(id), true),
            CourseSource(offset) => {
                self.course_source(offset)?;
            }
            Study(id) if s.docs[id].source.package()?.publication.is_some() => {
                self.study_course(id)
            }
            Study(id) => {
                let meta = &s.docs[id].source.package()?.meta;
                let language = meta.subject().to_owned();
                let target = meta.target_language().map(str::to_owned).or_else(|| {
                    s.windows
                        .last()?
                        .browser
                        .as_ref()?
                        .current
                        .target_language
                        .clone()
                });
                self.read_library(false);
                if let Some(i) = self.reader()
                    && self.session.windows[i].span.is_none()
                {
                    let start = self.session.position(id);
                    let words = &self.session.docs[id].words;
                    self.session.windows[i].span = words
                        .iter()
                        .find(|s| s.start >= start)
                        .copied()
                        .or_else(|| words.first().copied());
                    self.follow();
                }
                for k in [Dictionary, Grammar] {
                    let Some(n) = self
                        .session
                        .reference_for(k, Some(&language), target.as_deref())
                    else {
                        continue;
                    };
                    if let Some(i) = self
                        .session
                        .windows
                        .iter()
                        .rposition(|w| w.resource == Some(n))
                    {
                        self.raise(i);
                    } else {
                        self.open(k, n, None);
                        self.session.windows.last_mut()?.choose(Some(n));
                    }
                }
            }
            Parallel(id, to) => self.parallel(id, to),
            AlignSection(pos) => {
                let idx = s.windows.len() - 1;
                let win = &s.windows[idx];
                if win.layout.aligned
                    && s.docs[win.doc]
                        .alignment()?
                        .at(pos)
                        .is_some_and(|segment| !segment.fixed)
                {
                    self.marker = Some(MarkerDrag {
                        doc: win.doc,
                        from: pos,
                        origin: self.pointer,
                        moved: false,
                    });
                } else {
                    s.windows[idx].jump = Some(pos);
                    self.sync_readers(idx, pos);
                }
            }
            UndoSection => self.undo_section(),
            Link => {
                let i = s.windows.len() - 1;
                let win = &mut s.windows[i];
                win.linked = !win.linked;
                win.unmatched = false;
                let pos = win.top.unwrap_or(0);
                self.sync_readers(i, pos);
            }
            Passage(n) => self.edit_passage(n),
            Review(stage) => {
                if let Some(Editor {
                    purpose: Edit::Passage(_, _, st),
                    ..
                }) = self.editor.as_mut()
                {
                    *st = stage
                }
            }
            SaveNext => {
                let Edit::Passage(_, n, _) = self.editor.as_ref()?.purpose else {
                    return None;
                };
                self.commit(false);
                if self.editor.is_none() {
                    self.edit_passage(n + 1);
                }
            }
            Login(_) | Logout | Submissions => self.account_action(hit.action),
            Menu(m) => {
                self.language_search.clear();
                self.menu_offset = 0.;
                self.menu_limit = 0.;
                self.menu = Some(m)
            }
            DeleteDesk => {
                if s.parked_main.is_some() {
                    self.editor = Some(Editor::new(Edit::DeleteDesk, String::new()));
                }
            }
            NameDesk(new) => {
                let mut e = Editor::new(
                    Edit::DeskName(new),
                    if new { String::new() } else { s.name.clone() },
                );
                e.selected_all = true;
                self.editor = Some(e);
            }
            SwitchDesk(i) => {
                if i < s.parked.len() {
                    self.switch_desk(i);
                }
            }
            Locale(i) => s.lang = i,
            Appearance(skin) => s.skin = skin,
            Ground(bg) => {
                s.scholar_bg = bg;
                s.skin = Skin::Scholar;
            }
            CustomGround => self.editor = Some(Editor::new(Edit::Background, String::new())),
            PickResource(id) => {
                let w = s.windows.last_mut()?;
                if w.kind.accepts(s.docs.get(id)?.source.package()?) {
                    w.choose(Some(id));
                }
            }
            FindResources(kind) => {
                self.browse();
                self.visit(Page {
                    destination: Destination::Discover,
                    category: Some(kind),
                    ..Page::default()
                });
            }
            Category(category) => {
                let b = self.browser()?;
                if b.current.section() != category {
                    b.visit(Page {
                        category: Some(category),
                        ..b.current.list()
                    });
                }
            }
            Language(n) | TargetLanguage(n) => {
                let target = matches!(hit.action, TargetLanguage(_));
                let language = s.languages(target).get(n).cloned();
                let clear = !target
                    && language.as_ref().is_some_and(|language| {
                        let Some(output) = s
                            .windows
                            .last()
                            .and_then(|w| w.browser.as_ref())
                            .and_then(|b| b.current.target_language.as_deref())
                        else {
                            return false;
                        };
                        !s.docs
                            .iter()
                            .filter_map(|d| d.source.package().map(|p| &p.meta))
                            .chain(
                                s.store
                                    .iter()
                                    .flat_map(|v| v.index.resources.iter().map(|r| &r.meta)),
                            )
                            .any(|m| m.subject() == language && m.target_language() == Some(output))
                    });
                let b = self.browser()?;
                let mut next = b.current.clone();
                if target {
                    next.target_language = language;
                } else {
                    next.language = language;
                    if clear {
                        next.target_language = None;
                    }
                }
                next.scroll = 0.;
                b.visit(next);
            }
            FindTerm(_) | FormCell(..) => {
                self.lookup_link(hit.action);
            }
            ClearTopics => s.windows.last_mut()?.search_guide("", &s.docs),
            TopicSearch | Search => {
                let i = s.windows.len().checked_sub(1)?;
                let w = &s.windows[i];
                let mut editor = if hit.action == TopicSearch {
                    let value = if w.topic_filter.is_empty() {
                        w.topics(&s.docs).get(w.topic?).map_or("", |t| &t.label)
                    } else {
                        &w.topic_filter
                    };
                    Editor::new(Edit::TopicSearch(i), value.to_owned())
                } else {
                    Editor::new(Edit::Search(i), w.query().to_owned())
                };
                editor.selected_all = !editor.text.is_empty();
                self.editor = Some(editor);
            }
            Guide(topic) => {
                let w = s.windows.last_mut()?;
                if let Some(n) = topic {
                    if n >= w.topics(&s.docs).len() {
                        return None;
                    }
                    w.last_topic = n;
                }
                w.topic_filter.clear();
                w.topic_hits = None;
                w.selection.range = None;
                w.no_topic = false;
                w.topic = topic;
                w.scroll = 0.;
            }
            NewSlip => {
                let mut slip = Slip::new(String::new());
                slip.rect.2 = 312.;
                slip.rect.3 = 174.;
                self.add_slip(slip);
                self.active_slip = Some(self.session.slips.len() - 1);
            }
            SlipText(i) => {
                let i = self.raise_slip(i);
                self.active_slip = Some(i);
                let slip = &mut self.session.slips[i];
                if let Some(at) = slip.view.point(self.pointer) {
                    slip.view.place(at, false);
                }
                self.drag = Some((SlipText(i), self.pointer, slip.rect));
            }
            SlipCitation(i, n) => {
                let q = s.slips.get(i)?.page.quotes.get(n)?.clone();
                self.follow_citation(&q);
            }
            CloseSlip(i) => {
                if s.slips[i].page.text.is_empty() && s.slips[i].table.is_none() {
                    s.slips.remove(i);
                } else {
                    self.confirm_slip = Some(i);
                }
            }
            RemoveSlip(i) if confirmation == Some(i) => {
                s.slips.remove(i);
            }
            KeepSlip => {}
            ClipTable(start) => {
                let mut note = Slip::quotation(s.table_quote(start)?);
                note.fit(self.size);
                self.drag = Some((hit.action, self.pointer, note.rect));
                self.clipping = Some(note);
            }
            QuoteSlip => {
                if let Some(q) = self
                    .session
                    .excerpt()
                    .or_else(|| self.session.reader_quote(self.reader()?))
                {
                    self.add_slip(Slip::quotation(q))
                } else {
                    self.message("Select a passage first.".into())
                }
            }
            Extract(index, verb) => self.extract(index, verb),
            MoveSlip(i) | ResizeSlip(i) | ResizeSlipTop(i) => {
                let slip = s.slips.remove(i);
                let front = s.slips.len();
                let action = match hit.action {
                    ResizeSlip(_) => ResizeSlip(front),
                    ResizeSlipTop(_) => ResizeSlipTop(front),
                    _ => MoveSlip(front),
                };
                self.drag = Some((action, self.pointer, slip.rect));
                s.slips.push(slip);
            }
            Bring(i) => {
                self.focus = false;
                self.raise(i)
            }
            CourseTool(id) => {
                self.focus = false;
                if let Some(i) = s.windows.iter().rposition(|w| w.resource == Some(id)) {
                    self.raise(i);
                } else {
                    let k = if s.docs[id].source.package()?.meta.kind == Resource::Dictionary {
                        Dictionary
                    } else {
                        Grammar
                    };
                    self.open(k, id, None);
                    self.session.windows.last_mut()?.choose(Some(id));
                }
            }
            Open(k) => self.open(k, 0, None),
            Library => self.browse(),
            WhatsNew => self.show_news(),
            RefreshNews => self.news.refresh(),
            NewsList(i) => {
                self.news.expanded = (self.news.expanded != Some(i)).then_some(i);
            }
            NewsLink(index, edition) => self.news_link(index, edition),
            Contents => {
                let win = s.windows.last()?;
                let v = s.docs[win.doc].source.volume()?;
                let book = v.chapters[v.chapter_at(win.jump.or(win.top).unwrap_or(0))].book;
                self.picker = Some(Picker {
                    book,
                    ..Default::default()
                });
            }
            DismissPicker => self.picker = None,
            Home => self.library_home(),
            Navigate(delta) => self.navigate(delta),
            Record => {
                let page = &self.browser()?.current;
                let next = Page {
                    record: !page.record,
                    scroll: 0.,
                    ..page.clone()
                };
                self.visit(next);
            }
            BrowseTab(destination) => {
                let b = self.browser()?;
                b.visit(Page {
                    destination,
                    ..b.current.list()
                });
            }
            Listing(i) => self.listing(i),
            Install(i) => self.start_download(Change::Install(i)),
            Shelf(i) => self.local_detail(i),
            Volume(n) if self.picker.is_some() => {
                self.picker = Some(Picker {
                    book: n,
                    ..Default::default()
                });
            }
            Volume(n) => {
                let doc = self.browser()?.current.doc?;
                let chapter = self.session.docs[doc]
                    .source
                    .volume()?
                    .chapters
                    .iter()
                    .position(|c| c.book == n)?;
                self.visit(Page {
                    destination: Destination::Mine,
                    doc: Some(doc),
                    chapter: Some(chapter),
                    ..Page::default()
                });
            }
            Chapter(n) if self.picker.is_some() => {
                self.picker = None;
                self.jump_to(n);
            }
            Chapter(n) => {
                let doc = self.browser()?.current.doc?;
                self.visit(Page {
                    destination: Destination::Mine,
                    doc: Some(doc),
                    chapter: Some(n),
                    ..Page::default()
                });
            }
            Read(new_view) => self.read_library(new_view),
            Turn(delta) => self.turn_chapter(delta),
            Refresh => self.refresh(),
            Issues => {
                let msg = s.issues.join("\n");
                self.message(msg)
            }
            AddPackage => return Some(AddPackage),
            #[cfg(target_os = "ios")]
            LibraryKeyboard => return Some(LibraryKeyboard),
            ClearFilter => {
                let b = self.browser()?;
                b.current = b.current.list();
            }
            Duplicate => {
                let w = s.windows.last()?;
                let (kind, doc, idx) = (w.kind, w.doc, s.windows.len() - 1);
                self.open(kind, doc, Some(idx))
            }
            Arrange => {
                self.focus = false;
                let mut offsets = std::collections::HashMap::new();
                for w in &mut s.windows {
                    let n = offsets.entry(w.kind).or_insert(0.);
                    w.rect = layout(w.kind, self.size);
                    w.rect.0 += *n;
                    w.rect.1 += *n;
                    *n = (*n + 22.) % 110.;
                    w.constrain(self.size)
                }
            }
            Close => {
                self.focus = false;
                let closed = s.windows.pop()?;
                if let Some(mut v) = closed.notebook {
                    v.filter.clear();
                    s.last_notebook = Some(v);
                }
                if closed.kind == Reader {
                    if let Some(pos) = closed.jump.or(closed.top) {
                        s.positions.insert(closed.doc, pos);
                    }
                    self.follow();
                }
            }
            ReferenceWord(index, span) => {
                let w = s.windows.last_mut()?;
                w.selection.range = Some((index, span));
                self.drag = Some((hit.action, self.pointer, w.rect));
            }
            Word(span) => {
                let w = s.windows.last_mut()?;
                w.span = Some(span);
                self.drag = Some((hit.action, self.pointer, w.rect));
                if w.layout.peer.is_none() {
                    let idx = s.windows.len() - 1;
                    self.sync_readers(idx, span.start);
                }
                self.follow()
            }
            File => {
                return Some(File);
            }
            CheckUpdates | Copy | CopyReference | Paste => return Some(hit.action),
            Focus => self.focus = !self.focus,
            History(delta) => {
                let w = s.windows.last_mut()?;
                if let Some(index) = w
                    .position
                    .checked_add_signed(delta as isize)
                    .filter(|&i| i < w.history.len())
                {
                    w.position = index;
                    w.results = None;
                    w.scroll = 0.
                }
            }
            Zoom(d) => {
                let w = s.windows.last_mut()?;
                w.zoom = (w.zoom + d).clamp(-3, 8);
                // A selection can be many chapters away after manual scrolling.
                if w.kind == Reader {
                    w.jump = w.jump.or(w.top);
                } else if w.kind == Notebook {
                    w.reveal = true;
                }
            }
            Move | Resize if !self.focus => {
                self.drag = Some((hit.action, self.pointer, s.windows.last()?.rect))
            }
            Annotate => self.annotate(),
            Note(i) => {
                let w = s.windows.last_mut()?;
                w.span = Some(s.docs[w.doc].notes[i].span);
                self.annotate()
            }
            NextNote => {
                let reader = self.reader()?;
                if reader + 1 != self.session.windows.len() {
                    self.raise(reader);
                }
                let w = self.session.windows.last_mut()?;
                let notes = &self.session.docs[w.doc].notes;
                if !notes.is_empty() {
                    let next = notes
                        .iter()
                        .position(|a| Some(a.span) == w.span)
                        .map_or(0, |i| (i + 1) % notes.len());
                    w.span = Some(notes[next].span);
                    w.reveal = true;
                    self.annotate();
                }
            }
            Save => self.commit(false),
            Cancel => self.editor = None,
            Delete => self.editor.as_mut()?.confirm = true,
            ConfirmDelete => self.commit(true),
            _ => {}
        }
        None
    }
    pub fn draw(&mut self, c: &mut Canvas) {
        self.poll_download();
        self.poll_news();
        self.sync_course();
        crate::ui::draw(self, c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Action::*;
    fn press(d: &mut Desk, action: Action, kind: Option<Kind>) {
        let window = kind.map(|k| d.session.windows.iter().rposition(|w| w.kind == k).unwrap());
        d.pointer = [10., 10.];
        d.hits = vec![Hit {
            rect: Rect(0., 0., 20., 20.),
            window,
            action,
        }];
        d.click();
        d.release();
    }
    fn win(d: &Desk, kind: Kind) -> &Window {
        d.session
            .windows
            .iter()
            .rev()
            .find(|w| w.kind == kind)
            .unwrap()
    }
    fn center(d: &Desk, action: Action) -> [f32; 2] {
        let Rect(x, y, w, h) = d
            .hits
            .iter()
            .rev()
            .find(|hit| hit.action == action)
            .unwrap()
            .rect;
        [x + w / 2., y + h / 2.]
    }
    fn fixture_books() -> Catalog {
        Catalog::scan(&[], &["data/library/gallic-war.losbook".into()])
    }
    fn fixture(size: [f32; 2]) -> Desk {
        Desk::new(size, Some(Desk::fresh(size, fixture_books())))
    }
    fn restore(bytes: &[u8]) -> Option<Session> {
        Session::load_with(bytes, |_| fixture_books())
    }
    fn imported() -> Desk {
        let mut d = fixture([1280., 820.]);
        d.import(
            "Exercise".into(),
            "Amīcōrum.\r\n\r\nAmīcōrum verba, puellae.".into(),
        );
        d
    }
    #[test]
    fn annotations_follow_the_actual_passage() {
        let mut d = imported();
        let src = d.session.docs[1].source.text().to_owned();
        let mut c = Canvas::new().unwrap();
        let mut draw = |d: &mut Desk| {
            c.begin([1280, 820], 1.);
            d.draw(&mut c)
        };
        draw(&mut d);
        let start = center(&d, Word(d.session.docs[1].words[1]));
        let end = center(&d, Word(d.session.docs[1].words[2]));
        d.motion(start);
        d.click();
        d.motion(end);
        d.release();
        assert_eq!(d.selected_text(), "Amīcōrum verba");
        draw(&mut d);
        d.motion(center(&d, Annotate));
        d.click();
        d.editor.as_mut().unwrap().insert("A phrase");
        draw(&mut d);
        d.motion(center(&d, Save));
        d.click();
        press(&mut d, Duplicate, Some(Reader));
        press(&mut d, Zoom(4), Some(Reader));
        d.resize([920., 650.]);
        draw(&mut d);
        assert_eq!(d.hits.iter().filter(|h| h.action == Note(0)).count(), 2);
        let bytes = d.session.save().unwrap();
        let mut restored = Desk::new(d.size, Some(restore(&bytes).unwrap()));
        let doc = &restored.session.docs[1];
        assert_eq!(doc.notes[0].span.start, src.rfind("Amīcōrum").unwrap());
        assert_eq!(doc.source.text(), src);
        assert!(restored.session.docs[0].notes.is_empty());
        press(&mut restored, Note(0), Some(Reader));
        let ed = restored.editor.as_mut().unwrap();
        assert_eq!(ed.text, "A phrase");
        ed.insert("!");
        restored.commit(false);
        assert_eq!(restored.session.docs[1].notes[0].text, "A phrase!");
        restored.annotate();
        restored.commit(true);
        assert!(restored.session.docs[1].notes.is_empty());
        assert_eq!(restored.session.docs[1].source.text(), src);
    }
    fn add_references(d: &mut Desk) {
        for (kind, folder) in [(Dictionary, "whitaker"), (Grammar, "bennett")] {
            let p = crate::packages::Package::load(std::path::Path::new(&format!(
                "data/library/{folder}.losbook"
            )))
            .unwrap();
            let id = d.session.docs.len();
            d.session.docs.push(Document::package(p));
            d.session
                .windows
                .iter_mut()
                .find(|w| w.kind == kind)
                .unwrap()
                .choose(Some(id));
        }
    }
    #[test]
    fn lookup_works_for_unprepared_text_at_three_scales() {
        let mut c = Canvas::new().unwrap();
        for (size, scale) in [([1280, 820], 1.), ([1152, 810], 1.25), ([2560, 1640], 2.)] {
            let mut d = imported();
            add_references(&mut d);
            d.resize(size.map(|n| n as f32 / scale));
            for span in d.session.docs[1].words.clone() {
                c.begin(size, scale);
                d.draw(&mut c);
                d.motion(center(&d, Word(span)));
                d.click();
                d.release();
                assert_eq!(d.selected_text(), d.session.docs[1].slice(span));
                assert_eq!(d.selected_text(), win(&d, Dictionary).query());
                d.draw(&mut c);
                assert!(!win(&d, Dictionary).results().is_empty());
            }
        }
    }
    #[test]
    fn references_have_independent_history() {
        let mut d = imported();
        d.step(1);
        press(&mut d, Duplicate, Some(Dictionary));
        d.step(2);
        let mut refs = d.session.windows.iter().filter(|w| w.kind == Dictionary);
        assert_eq!(refs.next().unwrap().query(), "verba");
        assert_eq!(refs.next().unwrap().query(), "verba");
        press(&mut d, Search, Some(Dictionary));
        d.editor.as_mut().unwrap().insert("civitas");
        d.commit(false);
        assert_eq!(
            d.session
                .windows
                .iter()
                .find(|w| w.kind == Dictionary)
                .unwrap()
                .query(),
            "verba"
        );
        press(&mut d, History(-1), Some(Dictionary));
        assert_eq!(win(&d, Dictionary).query(), "verba");
        press(&mut d, History(1), Some(Dictionary));
        assert_eq!(win(&d, Dictionary).query(), "civitas");
        d.step(1);
        assert_eq!(win(&d, Dictionary).query(), "puellae");
        press(&mut d, Close, Some(Dictionary));
        assert_eq!(win(&d, Dictionary).query(), "puellae");
    }
    #[test]
    fn stale_or_corrupt_ranges_are_rejected() {
        let mut d = imported();
        d.session.windows.last_mut().unwrap().span = Some(Span { start: 1, end: 3 });
        assert!(restore(&d.session.save().unwrap()).is_none());
        assert!(restore(b"bad").is_none());
    }
    #[test]
    fn window_positions_and_lookups_round_trip() {
        let mut d = imported();
        press(&mut d, Search, Some(Dictionary));
        d.editor.as_mut().unwrap().insert("civitas");
        d.commit(false);
        let mut c = Canvas::new().unwrap();
        c.begin([1280, 820], 1.);
        d.draw(&mut c);
        d.motion(center(&d, Move));
        d.click();
        d.motion([3000., -500.]);
        d.release();
        let w = win(&d, Dictionary);
        assert_eq!(w.rect.1, 45.);
        assert!(w.rect.0 + w.rect.2 <= 1280.);
        let bytes = d.session.save().unwrap();
        let d = Desk::new(d.size, Some(restore(&bytes).unwrap()));
        assert_eq!(win(&d, Dictionary).query(), "civitas");
        assert_eq!(win(&d, Dictionary).rect.1, 45.);
    }

    #[test]
    fn switch_skins_through_menu_without_disturbing_the_books() {
        let mut d = imported();
        d.step(1);
        d.annotate();
        d.editor.as_mut().unwrap().insert("genitive?");
        d.commit(false);
        press(&mut d, Zoom(2), Some(Reader));
        let mut canvas = Canvas::new().unwrap();
        let mut draw = |d: &mut Desk| {
            canvas.begin([1280, 820], 1.);
            d.draw(&mut canvas);
        };
        draw(&mut d);
        let before = d.session.save().unwrap();
        assert_eq!(d.session.skin, Skin::DarkLeather);
        for skin in [
            Skin::Scholar,
            Skin::LightOak,
            Skin::SlateLeather,
            Skin::DarkLeather,
        ] {
            for a in [Menu(3), Appearance(skin)] {
                draw(&mut d);
                d.motion(center(&d, a));
                assert_eq!(d.hit().unwrap().action, a);
                d.click();
                d.release();
            }
            draw(&mut d);
            assert_eq!(d.session.skin, skin);
            assert_eq!(restore(&d.session.save().unwrap()).unwrap().skin, skin);
        }
        assert_eq!(d.session.save().unwrap(), before);
        press(&mut d, CustomGround, None);
        d.editor.as_mut().unwrap().insert("#ZZZZZZ");
        d.commit(false);
        assert!(d.editor.as_ref().unwrap().invalid);
        assert_eq!(d.session.scholar_bg, WARM);
        d.escape();
        press(&mut d, CustomGround, None);
        d.editor.as_mut().unwrap().insert("#efe8db");
        d.commit(false);
        let restored = restore(&d.session.save().unwrap()).unwrap();
        assert_eq!(restored.scholar_bg, 0xefe8db);
        assert_eq!(restored.skin, Skin::Scholar);
    }

    #[test]
    fn sticky_note_stays_on_desk_when_reader_moves_or_closes() {
        let mut d = fixture([1280., 820.]);
        press(&mut d, NewSlip, None);
        assert!(d.editor.is_none() && d.writing());
        d.write_page("Remember");
        let id = d.session.slips.len() - 1;
        d.session.slips[id].rect.0 = 60.;
        d.session.slips[id].rect.1 = 100.;
        assert_eq!(d.session.slips[id].rect.0, 60.);
        press(&mut d, Raise, Some(Reader));
        press(&mut d, Raise, Some(Dictionary));
        press(&mut d, Appearance(Skin::Scholar), None);
        let mut d = Desk::new(d.size, restore(&d.session.save().unwrap()));
        assert_eq!(d.session.slips[id].rect.0, 60.);
        let mut c = Canvas::new().unwrap();
        c.begin([1280, 820], 1.);
        d.draw(&mut c);
        let r = win(&d, Reader).rect;
        d.motion([r.0 + 100., r.1 + 10.]);
        d.click();
        d.motion([r.0 + 120., r.1 + 20.]);
        d.release();
        assert_ne!(win(&d, Reader).rect.0, r.0);
        assert_eq!(d.session.slips[id].rect.0, 60.);
        press(&mut d, Close, Some(Reader));
        assert_eq!(d.session.slips[id].rect.0, 60.);
        assert_eq!(d.session.slips[id].rect.1, 100.);
        press(&mut d, CloseSlip(id), None);
        assert_eq!(d.confirm_slip, Some(id));
        d.escape();
        assert_eq!(d.session.slips[id].page.text, "Remember");
    }

    #[test]
    fn references_use_local_paragraphs_and_slips_are_snapshots() {
        let mut d = imported();
        d.session.windows.last_mut().unwrap().span = Some(Span {
            start: 0,
            end: d.session.docs[1].words[2].end,
        });
        assert_eq!(
            d.citation().unwrap(),
            "Exercise  ·  ¶1–2  ·  “Amīcōrum. Amīcōrum verba”"
        );
        press(&mut d, QuoteSlip, None);
        let quote = d.citation().unwrap();
        d.step(1);
        let q = &d.session.slips.last().unwrap().page.quotes[0];
        assert_eq!(
            format!(
                "{}  ·  “{}”",
                q.label,
                q.text.split_whitespace().collect::<Vec<_>>().join(" ")
            ),
            quote
        );
        assert_eq!(
            Document::new("".into(), "\ra\rb\r \t\rc\n\nd".into()).paragraphs,
            vec![1, 8, 11]
        );
        add_references(&mut d);
        press(&mut d, Guide(Some(3)), Some(Grammar));
        press(&mut d, Extract(0, None), Some(Grammar));
        assert!(
            d.session
                .slips
                .last()
                .unwrap()
                .page
                .text
                .contains("Alphabet")
        );
        press(&mut d, Guide(None), Some(Grammar));
        let mut c = Canvas::new().unwrap();
        c.begin([1280, 820], 1.);
        d.draw(&mut c);
        let index = win(&d, Grammar)
            .results()
            .iter()
            .position(|m| m.forms.is_some())
            .unwrap();
        press(&mut d, Extract(index, None), Some(Grammar));
        let slip = d.session.slips.last().unwrap();
        assert_eq!(slip.query, "Amīcōrum");
        assert!(slip.table.is_some());
    }

    #[test]
    fn citation_and_reader_controls_at_three_scales() {
        let mut c = Canvas::new().unwrap();
        for (size, scale) in [
            ([860, 610], 1.),
            ([1152, 810], 1.25),
            ([1280, 820], 1.),
            ([2560, 1640], 2.),
        ] {
            let mut d = fixture(size.map(|n| n as f32 / scale));
            c.begin(size, scale);
            d.draw(&mut c);
            let link = d
                .hits
                .iter()
                .find(|h| h.action == CopyReference)
                .unwrap()
                .rect;
            assert_eq!(link.0, 0.);
            assert_eq!(link.1 + link.3, d.size[1]);
            for action in [CopyReference, Annotate] {
                d.motion(center(&d, action));
                assert_eq!(d.hit().unwrap().action, action);
            }
        }
    }
    #[test]
    fn installed_edition_keeps_source_addresses_and_offline_identity() {
        let mut d = fixture([1280., 820.]);
        let doc = &d.session.docs[0];
        let v = doc.source.volume().unwrap();
        assert_eq!(v.sections.len(), 2150);
        assert_eq!(doc.paragraphs.len(), v.sections.len());
        assert_eq!(v.chapters.len(), 404);
        assert_eq!(v.sections.first().unwrap(), "1.1.1");
        assert_eq!(v.sections.last().unwrap(), "8.55.2");
        assert!(doc.source.text().ends_with("Contendit […]"));
        assert!(v.sections.windows(2).any(|w| w == ["6.24.4", "6.24.6"]));
        assert!(v.sections.windows(2).any(|w| w == ["7.58.3", "7.58.5"]));
        for (i, &start) in doc.paragraphs.iter().enumerate() {
            assert_eq!(
                doc.address(Span {
                    start,
                    end: start + 1
                })
                .split_whitespace()
                .last(),
                Some(v.sections[i].as_str())
            );
        }
        for ch in &v.chapters {
            assert!(doc.paragraphs.binary_search(&ch.start).is_ok());
        }
        assert!(d.citation().unwrap().contains("Caes. Gal. 1.1.1"));
        d.turn_chapter(1);
        assert!(d.citation().unwrap().contains("Caes. Gal. 1.2.1"));
        d.annotate();
        d.editor.as_mut().unwrap().insert("Chapter II");
        d.commit(false);
        let bytes = d.session.save().unwrap();
        assert!(bytes.len() < 5000);
        let restored = Desk::new(d.size, Some(restore(&bytes).unwrap()));
        assert_eq!(restored.session.docs.len(), 1);
        assert_eq!(restored.session.docs[0].notes[0].text, "Chapter II");
        assert_eq!(restored.citation(), d.citation());
    }

    #[test]
    fn library_targets_last_chapter_then_continues_into_hirtius() {
        let mut d = fixture([860., 610.]);
        let mut canvas = Canvas::new().unwrap();
        let mut draw = |d: &mut Desk| {
            canvas.begin([860, 610], 1.);
            d.draw(&mut canvas);
        };
        let v = d.session.docs[0].source.volume().unwrap();
        let last = v
            .chapters
            .iter()
            .position(|ch| ch.book == 7 && ch.number == 90)
            .unwrap();
        let starts: Vec<_> = v.chapters.iter().map(|ch| ch.start).collect();
        for a in [Library, Shelf(0), Volume(7), Chapter(last), Read(false)] {
            draw(&mut d);
            if a == Chapter(last) {
                let r = win(&d, Books).rect;
                d.motion([r.0 + 20., r.1 + 100.]);
                d.scroll(10000.);
                draw(&mut d);
            }
            let target = d.hits.iter().find(|h| h.action == a).unwrap().rect;
            d.motion([target.0 + target.2 * 0.5, target.1 + target.3 * 0.5]);
            assert!(d.pointer[0] < 860. && d.pointer[1] < 610.);
            assert_eq!(d.hit().unwrap().action, a);
            d.click();
            d.release();
        }
        draw(&mut d);
        assert_eq!(d.session.position(0), starts[last]);
        assert!(d.citation().unwrap().contains("Caes. Gal. 7.90.1"));
        let reader = d.reader().unwrap();
        d.session.windows[reader].rect.2 += 65.;
        draw(&mut d);
        assert_eq!(d.session.position(0), starts[last]);
        d.turn_chapter(1);
        draw(&mut d);
        assert_eq!(d.session.position(0), starts[last + 1]);
        assert!(d.citation().unwrap().contains("Hirt. Gal. 8.0.1"));
        d.browse();
        press(&mut d, Chapter(starts.len() - 1), None);
        d.read_library(true);
        draw(&mut d);
        assert_eq!(
            d.session
                .windows
                .iter()
                .filter(|w| w.kind == Reader)
                .count(),
            2
        );
        assert_eq!(d.session.position(0), *starts.last().unwrap());
        press(&mut d, Close, Some(Reader));
        assert_eq!(d.session.position(0), starts[last + 1]);
        press(&mut d, Close, Some(Reader));
        d.browse();
        d.read_library(false);
        draw(&mut d);
        assert_eq!(d.session.position(0), starts[last + 1]);
    }
    #[test]
    fn reader_popup_leaves_browser_history_alone() {
        let mut d = fixture([860., 610.]);
        d.browse();
        d.filter_library("Caesar");
        d.read_library(false);
        let mut canvas = Canvas::new().unwrap();
        let mut click = |d: &mut Desk, a: Action| {
            canvas.begin([860, 610], 1.);
            d.draw(&mut canvas);
            d.motion(center(d, a));
            assert_eq!(d.hit().unwrap().action, a);
            d.click();
            d.release();
        };
        let last = d.session.docs[0]
            .source
            .volume()
            .unwrap()
            .chapters
            .iter()
            .position(|c| c.book == 7 && c.number == 90)
            .unwrap();
        for a in [Contents, Volume(7), Chapter(last)] {
            click(&mut d, a);
        }
        assert!(d.picker.is_none());
        assert!(d.citation().unwrap().contains("7.90.1"));
        click(&mut d, Contents);
        assert_eq!(d.picker.as_ref().unwrap().book, 7);
        d.escape();
        assert!(d.picker.is_none());
        assert_eq!(d.session.windows.last().unwrap().kind, Reader);
        let browser = win(&d, Books).browser.as_ref().unwrap();
        assert_eq!(browser.current.filter, "Caesar");
        assert!(browser.current.doc.is_none() && browser.back.is_empty());
    }
    #[test]
    fn packages_appear_and_disappear_while_the_desk_is_open() {
        use std::{
            fs,
            time::{SystemTime, UNIX_EPOCH},
        };
        let root = std::env::temp_dir().join(format!(
            "los-books-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let scan = || Catalog::scan(std::slice::from_ref(&root), &[]);
        let size = [1280., 820.];
        let mut d = Desk::new(size, Some(Desk::fresh(size, scan())));
        let mut c = Canvas::new().unwrap();
        c.begin([1280, 820], 1.);
        d.draw(&mut c);
        assert!(d.browsing() && d.session.docs.is_empty());
        let folder = root.join("prose.losbook");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("manifest.json"),r#"{"id":"example","title":"Notes","author":"Vera","study_language":"de","work":"example","scheme":"example","schema":2,"dependencies":[],"version":"1.0.0","kind":"book","distribution":"private","format":"plain"}"#).unwrap();
        let body = "Ein Beispiel.\n\nEin zweiter Absatz.";
        fs::write(folder.join("text.txt"), body).unwrap();
        d.apply_catalog(scan());
        d.filter_library("vera");
        d.read_library(false);
        assert_eq!(win(&d, Reader).doc, 0);
        d.step(1);
        d.annotate();
        d.editor.as_mut().unwrap().insert("private");
        d.commit(false);
        let saved = d.session.save().unwrap();
        assert!(!std::str::from_utf8(&saved).unwrap().contains("zweiter"));
        let second = root.join("second.losbook");
        fs::create_dir(&second).unwrap();
        fs::write(second.join("manifest.json"),r#"{"id":"two","title":"Second","study_language":"en","author":"B","work":"two","scheme":"two","schema":2,"dependencies":[],"version":"1.0.0","kind":"book","distribution":"private","format":"sections","citation":"Ex.","parts":[{"number":19,"label":"XIX","citation":"Extra"}]}"#).unwrap();
        let sections = second.join("sections.tsv");
        fs::write(&sections, "1.1.1\tOne.\n19.4.2\tLast.").unwrap();
        d.apply_catalog(scan());
        assert_eq!(d.session.docs.len(), 2);
        let second_doc = &d.session.docs[1];
        assert_eq!(
            second_doc.address(*second_doc.words.last().unwrap()),
            "Extra 19.4.2"
        );
        fs::write(&sections, "1.1.1\tOne.\n1.1.1\tDuplicate.").unwrap();
        d.apply_catalog(scan());
        assert_eq!(d.session.issues.len(), 1);
        assert_eq!(d.session.docs[0].notes[0].text, "private");
        fs::rename(&folder, root.join("hidden")).unwrap();
        d.apply_catalog(scan());
        assert_eq!(d.reader(), None);
        assert!(d.browsing());
        fs::rename(root.join("hidden"), &folder).unwrap();
        fs::write(folder.join("text.txt"), "Revised text").unwrap();
        d.apply_catalog(scan());
        assert!(d.session.docs.last().unwrap().notes.is_empty());
        fs::write(folder.join("text.txt"), body).unwrap();
        d.apply_catalog(scan());
        assert!(d.session.docs[0].source.available());
        assert_eq!(d.session.docs[0].notes[0].text, "private");
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn library_is_a_persistent_independent_browser_window() {
        let mut d = imported();
        d.browse();
        let mut c = Canvas::new().unwrap();
        let mut draw = |d: &mut Desk| {
            c.begin([1280, 820], 1.);
            d.draw(&mut c);
        };
        draw(&mut d);
        let r = win(&d, Books).rect;
        assert_eq!(r.0, (d.size[0] - r.2) / 2.);
        d.motion([r.0 + r.2 / 2., r.1 + 20.]);
        assert_eq!(d.hit().unwrap().action, Move);
        d.click();
        d.motion([d.pointer[0] - 42., d.pointer[1] + 8.]);
        d.release();
        draw(&mut d);
        let moved = win(&d, Books).rect;
        assert_eq!(moved.0, r.0 - 42.);
        d.motion([moved.0 + moved.2 - 6., moved.1 + moved.3 - 6.]);
        assert_eq!(d.hit().unwrap().action, Resize);
        d.click();
        d.motion([d.pointer[0] - 30., d.pointer[1] - 50.]);
        d.release();
        assert_eq!(win(&d, Books).rect.2, r.2 - 30.);
        d.filter_library("exer");
        let resized = win(&d, Books).rect;
        d.browse();
        let centered = win(&d, Books).rect;
        assert_eq!(centered.0, (d.size[0] - centered.2) / 2.);
        assert_eq!(
            (centered.1, centered.2, centered.3),
            (resized.1, resized.2, resized.3)
        );
        press(&mut d, Shelf(1), Some(Books));
        d.navigate(-1);
        assert_eq!(d.browser().unwrap().current.filter, "exer");
        d.navigate(1);
        assert_eq!(d.browser().unwrap().current.doc, Some(1));
        press(&mut d, Duplicate, Some(Books));
        press(&mut d, Home, Some(Books));
        d.filter_library("hirtius");
        let bytes = d.session.save().unwrap();
        let mut d = Desk::new(d.size, Some(restore(&bytes).unwrap()));
        let mut browsers = d.session.windows.iter().filter_map(|w| w.browser.as_ref());
        assert_eq!(browsers.next().unwrap().current.doc, Some(1));
        assert_eq!(browsers.next().unwrap().current.filter, "hirtius");
        d.read_library(false);
        assert!(!d.browsing());
        assert_eq!(
            d.session.windows.iter().filter(|w| w.kind == Books).count(),
            2
        );
        draw(&mut d);
        let word = d.session.docs[0].words[2];
        d.motion(center(&d, Word(word)));
        d.click();
        d.release();
        assert_eq!(d.selected_text(), d.session.docs[0].slice(word));
    }
}
