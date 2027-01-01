// SPDX-License-Identifier: MPL-2.0
mod authoring;
mod discover;
mod help;
mod menu;
mod news;
mod notebook;
mod reference_selection;
mod search;
use crate::library::Destination;
mod parallel;
mod tables;
use crate::packages::Resource;
use crate::{
    desk::*,
    document::{Document, Span},
    latin,
    library::Browser,
    paint::{Canvas, Face::*, Rect},
    skin::*,
    study::Slip,
};
use Action::*;
use Kind::*;
use tables::Grid;

const FAINT: u32 = 0x665e57;
const SELECT: u32 = 0xfbe4ab;
const REFERENCE_SELECTION: u32 = 0xcbddee;

// Each text flow has one contiguous selection. Include the gap before the
// next selected word on this line, without changing the word's hit target.
#[derive(Default)]
struct SelectionRun {
    previous: Option<(f32, f32)>,
}
impl SelectionRun {
    fn join(&mut self, rect: Rect) -> Rect {
        let Rect(x, y, w, h) = rect;
        let previous = self.previous.replace((y, x + w));
        if let Some((line, right)) = previous
            && line == y
            && right < x
        {
            return Rect(right, y, x + w - right, h);
        }
        rect
    }
}

const CASES: [&str; 6] = ["Nom.", "Gen.", "Dat.", "Acc.", "Abl.", "Voc."];
const LINK: &str = "M10 13Q13 16 16 13L21 8Q25 1 16 2L12 6M14 11Q11 8 8 11L3 16Q-1 23 8 22L12 18";
const CLOSE: &str = "M6 6L18 18M6 18L18 6";
const FULL: &str = "M3 9V4H9M15 4H21V9M21 15V20H15M9 20H3V15";
const WINDOWS: &str = "M8 8H21V21H8ZM8 12H21M5 16H3V3H16V5M3 7H5";
const STICKY: &str = "M4 3H20V14L13 21H4ZM13 21V14H20M8 8H16M8 11H12";
const COPY: &str = "M8 8H20V21H8ZM4 16V3H15";
const GRIP: &str = "M7 20L20 7M14 20L20 14";
const PLUS: &str = "M5 12H19M12 5V19";
const CHEV: &str = "M6 9L12 15L18 9";
use crate::paint::Face::Ui as UiFont;
use unicode_segmentation::UnicodeSegmentation;
const LENS: &str = "M17 17L22 22M18 10.5A7.5 7.5 0 1 1 3 10.5A7.5 7.5 0 1 1 18 10.5Z";
const PENCIL: &str = "M4 16L16 4Q18 2 20 4Q22 6 20 8L8 20L3 21ZM14 6L18 10";
const REFRESH: &str = "M20 11A8 8 0 1 0 19 16M20 4V11H13";
const BACK: &str = "M15 5L8 12L15 19";
const AHEAD: &str = "M9 5L16 12L9 19";
const NOTE: &str = "M3 4H21V17H11L6 21V17H3ZM7 9H17M7 12H14";

struct Ui<'a> {
    account: &'a Account,
    language_search: &'a str,
    reference_paint: reference_selection::ReferencePaint,
    inline: Option<&'a Editor>,
    c: &'a mut Canvas,
    hits: &'a mut Vec<Hit>,
    id: Option<usize>,
    mouse: [f32; 2],
    lang: usize,
    skin: Skin,
}
impl Ui<'_> {
    fn t(&self, en: &'static str, de: &'static str, la: &'static str) -> &'static str {
        [en, de, la][self.lang]
    }
    fn hit(&mut self, r: Rect, a: Action) -> bool {
        self.hits.push(Hit {
            rect: r,
            window: self.id,
            action: a,
        });
        r.contains(self.mouse)
    }
    fn button(&mut self, a: Action, x: f32, y: f32, path: &'static str) {
        let rect = Rect(x - 14., y - 14., 28., 28.);
        let hover = self.hit(rect, a);
        if hover {
            self.c.fill(rect, 0., 0xf1e9dc)
        }
        self.c.icon(
            path,
            x - 8.,
            y - 8.,
            16.,
            1.75,
            if hover { INK } else { FAINT },
        );
    }
    fn type_buttons(&mut self, x: f32, cy: f32, zoom: i32) {
        for (delta, cx, size) in [(-1, x, 13.), (1, x + 28., 18.)] {
            let r = Rect(cx - 14., cy - 14., 28., 28.);
            let enabled = (-3..=8).contains(&(zoom + delta));
            if enabled && self.hit(r, Zoom(delta)) {
                self.c.fill(r, 0., 0xf1e9dc);
            }
            self.c.center(
                Roman,
                size,
                cx,
                cy + 6.,
                "A",
                if enabled { FAINT } else { LINE },
            );
        }
    }
    fn name(&self, k: Kind) -> &'static str {
        match k {
            Notebook => self.t("Notebook", "Notizbuch", "Commentāriī"),
            Reader => self.t("Reader", "Leser", "Liber"),
            Dictionary => self.t("Dictionary", "Wörterbuch", "Lexicon"),
            News => self.t("What’s New", "Neuigkeiten", "Quid novī?"),
            Books => self.t("Library", "Bibliothek", "Bibliothēca"),
            Grammar => self.t("Grammar", "Grammatik", "Grammatica"),
        }
    }
    fn part_tabs(&mut self, doc: &Document, width: f32) -> (Vec<(u32, String, Rect)>, f32) {
        let m = &doc.source.package().unwrap().meta;
        let mut tabs = Vec::new();
        let (mut x, mut y) = (0., 0.);
        let mut last = None;
        for ch in &doc.source.volume().unwrap().chapters {
            if last == Some(ch.book) {
                continue;
            }
            last = Some(ch.book);
            let label = m.part_label(ch.book);
            let w = (self.c.width(Roman, 14., &label) + 18.).clamp(34., width);
            if x + w > width + 0.1 {
                x = 0.;
                y += 32.;
            }
            tabs.push((ch.book, label, Rect(x, y, w, 28.)));
            x += w + 3.;
        }
        (tabs, y)
    }
    fn chapter_grid(
        &mut self,
        doc: &Document,
        area: Rect,
        mut line: f32,
        book: u32,
        index: usize,
    ) -> f32 {
        let m = &doc.source.package().unwrap().meta;
        let v = doc.source.volume().unwrap();
        let l = area.0;
        line += 6.;
        let (tabs, extra) = self.part_tabs(doc, area.2);
        for (part, label, Rect(x, y, w, h)) in tabs {
            let target = Rect(l + x, line + y, w, h);
            if self.clipped_hit(target, area, Volume(part)) || part == book {
                self.c
                    .fill(target, 0., if part == book { INK } else { SELECT });
            }
            self.c.center(
                Roman,
                14.,
                target.0 + w / 2.,
                target.1 + 19.,
                &label,
                if part == book { PAPER } else { INK },
            );
        }
        line += 54. + extra;
        let mut label = self.t("Chapters", "Kapitel", "Capita").to_string();
        if let Some(author) = m.part(book).and_then(|p| p.author.as_ref()) {
            label.push_str("    ·    ");
            label.push_str(author);
        }
        self.c.text(Italic, 14., l, line, &label, RED);
        line += 10.;
        let cols = (area.2 / 37.).floor().min(12.) as usize;
        let width = area.2 / cols as f32;
        let mut count = 0;
        for (n, ch) in v
            .chapters
            .iter()
            .enumerate()
            .filter(|(_, ch)| ch.book == book)
        {
            let rect = Rect(
                l + (count % cols) as f32 * width,
                line + (count / cols) as f32 * 27.,
                width - 2.,
                26.,
            );
            if self.clipped_hit(rect, area, Chapter(n)) || n == index {
                self.c
                    .fill(rect, 0., if n == index { SELECT } else { 0xf3ead9 });
            }
            self.c.center(
                Roman,
                14.,
                rect.0 + rect.2 / 2.,
                rect.1 + 18.,
                &m.chapter_label(book, ch.number),
                INK,
            );
            count += 1;
        }
        line += count.div_ceil(cols) as f32 * 27. + 21.;
        line
    }
    fn picker(&mut self, p: &mut Picker, win: &Window, doc: &Document, r: Rect, [w, h]: [f32; 2]) {
        let Some(v) = doc.source.volume() else { return };
        let index = v.chapter_at(win.top.unwrap_or(0));
        let width = (r.2 - 28.).clamp(320., 448.);
        let cols = ((width - 28.) / 37.).floor() as usize;
        let rows = v
            .chapters
            .iter()
            .filter(|ch| ch.book == p.book)
            .count()
            .div_ceil(cols);
        let (_, extra) = self.part_tabs(doc, width - 28.);
        let height = (135. + extra + rows as f32 * 27.).min(h - 60.);
        let x = (r.0 + r.2 - width - 12.).clamp(6., w - width - 6.);
        let y = (r.1 + 39.).min(h - height - 6.);
        let bounds = Rect(x, y, width, height);
        self.hits.clear();
        self.hit(Rect(0., 0., w, h), DismissPicker);
        self.hit(bounds, Raise);
        self.skin.popup(self.c, bounds);
        self.button(DismissPicker, x + width - 19., y + 18., CLOSE);
        self.c.clip(Rect(x + 14., y, width - 52., 35.));
        self.c.text(Italic, 16., x + 14., y + 24., &doc.title, INK);
        self.c.unclip();
        let area = Rect(x + 14., y + 34., width - 28., height - 40.);
        self.c.clip(area);
        let mark = (self.hits.len(), self.c.quads.len());
        let start = area.1 - p.scroll;
        let end = self.chapter_grid(doc, area, start, p.book, index);
        p.limit = (end - start - area.3 - 12.).max(0.);
        if p.scroll > p.limit {
            p.scroll = p.limit;
            self.hits.truncate(mark.0);
            self.c.quads.truncate(mark.1);
            self.chapter_grid(doc, area, area.1 - p.scroll, p.book, index);
        }
        self.c.unclip();
        if p.limit > 0. {
            let thumb = area.3 * area.3 / (area.3 + p.limit);
            self.c.fill(
                Rect(
                    x + width - 8.,
                    area.1 + (area.3 - thumb) * p.scroll / p.limit,
                    2.,
                    thumb,
                ),
                0.,
                LINE,
            );
        }
    }
    fn library(
        &mut self,
        session: &Session,
        b: &Browser,
        r: Rect,
        active: bool,
        focus: bool,
    ) -> f32 {
        const HOME: &str = "M3 11L12 3L21 11M5 10V21H10V15H14V21H19V10";
        let Rect(x, y, w, h) = r;
        let hover = self.hit(r, Raise);
        self.skin.page(self.c, r, active);
        self.hit(Rect(x, y, w, 39.), Move);
        let l = x + 21.;
        let right = x + w - 22.;
        let cy = y + 20.;
        for (cx, delta, icon, enabled) in [
            (l + 6., -1, BACK, !b.back.is_empty()),
            (l + 34., 1, AHEAD, !b.forward.is_empty()),
        ] {
            if enabled {
                self.button(Navigate(delta), cx, cy, icon)
            } else {
                self.c.icon(icon, cx - 8., cy - 8., 16., 1.5, LINE);
            }
        }
        self.button(Home, l + 64., cy, HOME);
        self.c
            .center(Italic, 16., x + w * 0.5, cy + 6., self.name(Books), INK);
        self.button(Refresh, right - 90., cy, REFRESH);
        self.button(Duplicate, right - 61., cy, WINDOWS);
        self.button(Focus, right - 32., cy, FULL);
        self.button(Close, right - 3., cy, CLOSE);
        self.c.fill(Rect(l, y + 39., right - l, 1.), 0., LINE);
        let page = &b.current;
        let doc = page.doc.map(|id| &session.docs[id]);
        self.library_tabs(session, page.destination, Rect(l, y + 41., right - l, 31.));
        let sy = y + 91.;
        self.c.icon(LENS, l, sy - 7., 14., 1.5, FAINT);
        let breadcrumb;
        let address = if let Some(doc) = doc {
            breadcrumb = format!("{}   /   {}", self.category_name(page.section()), doc.title);
            &breadcrumb
        } else if let Some(id) = &page.listing
            && let Some(item) = session
                .store
                .as_ref()
                .and_then(|s| s.index.resources.iter().find(|r| r.meta.id == *id))
        {
            breadcrumb = format!(
                "{}   /   {}",
                self.category_name(page.section()),
                item.meta.title
            );
            &breadcrumb
        } else if page.filter.is_empty() {
            self.t("Search…", "Suchen…", "Quaere…")
        } else {
            &page.filter
        };
        let show_sections = doc.is_none() && page.listing.is_none();
        let mut search_right = right - if session.issues.is_empty() { 0. } else { 100. };
        #[cfg(target_os = "ios")]
        if show_sections {
            self.hit(Rect(l, sy - 14., search_right - l, 28.), LibraryKeyboard);
        }
        if !show_sections {
            self.hit(
                Rect(l, sy - 14., search_right - l, 28.),
                BrowseTab(page.destination),
            );
        }
        if !page.filter.is_empty() {
            self.button(ClearFilter, search_right - 14., sy, CLOSE);
            search_right -= 28.;
        }
        self.c
            .clip(Rect(l + 21., sy - 14., search_right - l - 22., 28.));
        self.c.text(UiFont, 13., l + 22., sy + 5., address, FAINT);
        self.c.unclip();
        self.c.fill(Rect(l, y + 110., right - l, 1.), 0., LINE);
        let filters = if show_sections {
            self.sections(session, page, Rect(l, y + 111., right - l, 29.));
            self.c.fill(Rect(l, y + 140., right - l, 1.), 0., LINE);
            self.language_filters(page, Rect(l, y + 141., right - l, 29.));
            self.c.fill(Rect(l, y + 170., right - l, 1.), 0., LINE);
            60.
        } else {
            0.
        };
        let area = Rect(l, y + 114. + filters, right - l, h - 172. - filters);
        self.c.clip(area);
        let start = area.1 - page.scroll;
        let mut line = start;
        let mut place = String::new();
        let mut catalog_actions = None;
        if page.destination != Destination::Mine {
            let (end, actions) = self.discover(session, page, area, line);
            line = end;
            catalog_actions = Some(actions);
        } else if let Some(doc) = doc {
            let pos = session.position(page.doc.unwrap());
            let meta = doc.source.package().map(|p| &p.meta);
            line = wrapped(self.c, &doc.title, l, line + 26., area.2, 20., INK);
            if let Some(m) = meta {
                line = wrapped(
                    self.c,
                    &format!("{}   ·   {}", self.direction(m), m.author),
                    l,
                    line,
                    area.2,
                    14.,
                    BLUE,
                );
                if let Some(name) = &m.translator {
                    line = wrapped(
                        self.c,
                        &format!(
                            "{}    {name}",
                            self.t("Translation", "Übersetzung", "Versiō")
                        ),
                        l,
                        line,
                        area.2,
                        14.,
                        BLUE,
                    );
                }
                for info in m
                    .edition
                    .iter()
                    .chain(m.credit.iter())
                    .chain(m.description.iter())
                {
                    line = wrapped(self.c, info, l, line, area.2, 13., FAINT);
                }
            } else {
                line = wrapped(
                    self.c,
                    &format!(
                        "{}  ·  {} {}",
                        self.t("Plain text", "Text", "Textus"),
                        doc.words.len(),
                        self.t("words", "Wörter", "verba")
                    ),
                    l,
                    line,
                    area.2,
                    14.,
                    FAINT,
                );
            }
            let id = page.doc.unwrap();
            if let Some(draft) = doc.source.draft() {
                line = wrapped(self.c, &draft.progress(), l, line, area.2, 14., FAINT);
            }
            let dictionary = meta.is_some_and(|m| {
                matches!(
                    m.kind,
                    Resource::Dictionary | Resource::Grammar | Resource::Script
                )
            });
            let mut actions = vec![];
            if meta.is_some_and(|m| m.kind == Resource::Book)
                && session.docs.iter().any(|d| {
                    d.source.package().is_some_and(|p| {
                        matches!(p.meta.kind, Resource::Dictionary | Resource::Grammar)
                            && p.meta.subject() == meta.unwrap().subject()
                    })
                })
            {
                actions.push((Study(id), self.t("Study", "Studieren", "Studē")));
            }
            if !dictionary {
                actions.push((Translate(id), self.t("Translate…", "Übersetzen…", "Verte…")));
            }
            if doc.source.draft().is_some() {
                actions.push((
                    Author(Some(id)),
                    self.t("Edit / share…", "Bearbeiten…", "Mūtā…"),
                ));
            } else if meta.is_none() {
                actions.push((
                    Author(Some(id)),
                    self.t("Prepare book…", "Buch erstellen…", "Librum fac…"),
                ));
            }
            if meta.is_some() {
                actions.push((
                    Record,
                    if page.record {
                        self.t("Contents", "Inhalt", "Index")
                    } else {
                        self.t("Details", "Details", "Dē librō")
                    },
                ));
            }
            let width = (area.2 / actions.len() as f32).min(130.);
            for (i, (act, label)) in actions.into_iter().enumerate() {
                let r = Rect(l + i as f32 * width, line, width - 3., 27.);
                let hot = self.clipped_hit(r, area, act);
                self.c.fill(r, 0., if hot { SELECT } else { 0xefeae1 });
                self.c
                    .center(UiFont, 13., r.0 + r.2 / 2., line + 18., label, BLUE);
            }
            line += 36.;
            if !page.record {
                if !dictionary {
                    if let Some(store) = &session.store
                        && meta.is_some_and(|m| m.kind == Resource::Book)
                    {
                        for (index, release) in store.index.resources.iter().enumerate() {
                            let m = &release.meta;
                            if m.kind == Resource::Translation
                                && m.work == doc.work()
                                && page.accepts_target(m)
                                && session.installed_doc(&m.id).is_none()
                            {
                                let status = self.release_status(session, index).0;
                                line =
                                    self.translation_link(area, line, m, Listing(index), &status);
                            }
                        }
                    }
                    for (other, item) in session.docs.iter().enumerate().filter(|(_, d)| {
                        doc.related(d)
                            && !d.source.package().is_some_and(|p| {
                                p.meta.kind == Resource::Dictionary
                                    || (p.meta.kind == Resource::Translation
                                        && !page.accepts_target(&p.meta))
                            })
                    }) {
                        let r = Rect(l, line, area.2, 28.);
                        if self.clipped_hit(r, area, Parallel(id, other)) {
                            self.c.fill(r, 0., SELECT);
                        }
                        let mut name = item.title.clone();
                        if let Some(p) = item.source.package() {
                            name = format!(
                                "{}  ·  {}  ·  {}",
                                self.direction(&p.meta),
                                p.meta.translator.as_ref().unwrap_or(&p.meta.author),
                                item.title
                            );
                        }
                        self.c.icon(LINK, l, line + 7., 14., 1.6, BLUE);
                        self.c.text(UiFont, 13., l + 21., line + 19., &name, BLUE);
                        line += 29.;
                    }
                }
                if let Some(m) = meta
                    && m.kind == Resource::Book
                {
                    line = self.recommendations(session, m, page, area, line);
                }
                let mut preview = pos;
                if let Some(v) = doc.source.volume() {
                    let index = page.chapter.unwrap_or_else(|| v.chapter_at(pos));
                    let chapter = &v.chapters[index];
                    let book = chapter.book;
                    place = chapter.label.clone();
                    preview = chapter.start;
                    line = self.chapter_grid(doc, area, line, book, index);
                }
                let sample = doc
                    .slice(Span {
                        start: preview,
                        end: doc.source.text().len(),
                    })
                    .trim_start()
                    .lines()
                    .next()
                    .unwrap_or("");
                let mut excerpt: String = sample.chars().take(310).collect();
                if excerpt.len() < sample.len() {
                    excerpt.push('…');
                }
                self.c.fill(Rect(l, line, area.2, 1.), 0., LINE);
                line = wrapped(self.c, &excerpt, l, line + 24., area.2, 15., INK);
            } else if let Some(m) = meta {
                self.c.fill(Rect(l, line, area.2, 1.), 0., LINE);
                line += 24.;
                for (name, value) in [
                    ("Work", Some(&m.work)),
                    ("Edition ID", Some(&m.id)),
                    ("Version", Some(&m.version)),
                    ("Scheme", Some(&m.scheme)),
                    ("Composed", m.date.as_ref()),
                    ("Editor", m.editor.as_ref()),
                    ("Publisher", m.publisher.as_ref()),
                    ("Translated from", m.translated_from.as_ref()),
                    ("Rights holder", m.rights_holder.as_ref()),
                    ("License", m.license.as_ref()),
                    ("Source license", m.source_license.as_ref()),
                    ("Source", m.source.as_ref()),
                ] {
                    if let Some(value) = value {
                        let full = format!("{name}    {value}");
                        let mut part = String::new();
                        let mut width = 0.;
                        for ch in full.graphemes(true) {
                            let advance = self.c.width(Roman, 13., ch);
                            if width + advance > area.2 - 5. {
                                self.c.text(Roman, 13., l, line, &part, FAINT);
                                line += 18.;
                                width = 0.;
                                part.clear();
                            }
                            width += advance;
                            part.push_str(ch);
                        }
                        self.c.text(Roman, 13., l, line, &part, FAINT);
                        line += 20.;
                    }
                }
            }
        } else {
            let rows = b.rows(&session.docs);
            let count = format!(
                "{}   ·   {}",
                self.category_name(page.section()),
                rows.len()
            );
            self.c.text(Italic, 14., l, line + 22., &count, RED);
            if page.section() == Resource::Book {
                let new = Rect(right - 127., line + 3., 127., 27.);
                if self.clipped_hit(new, area, Author(None)) {
                    self.c.fill(new, 0., SELECT);
                }
                self.c.center(
                    UiFont,
                    13.,
                    right - 64.,
                    line + 22.,
                    self.t("New book…", "Neues Buch…", "Liber novus…"),
                    BLUE,
                );
            }
            line += 33.;
            if rows.is_empty() {
                let msg = if page.filter.is_empty()
                    && page.section() == Resource::Book
                    && page.language.is_none()
                    && page.target_language.is_none()
                {
                    self.t(
                        "Add a package or open a text.",
                        "Paket hinzufügen oder Text öffnen.",
                        "Librum adde.",
                    )
                } else {
                    self.t("No matching resources", "Keine Treffer", "Nihil inventum")
                };
                line = wrapped(self.c, msg, l, line + 24., area.2, 15., FAINT);
            }
            for group in rows {
                let id = group.primary;
                let item = &session.docs[id];
                let row = Rect(
                    l,
                    line,
                    area.2,
                    if group.translations.is_empty() {
                        66.
                    } else {
                        56.
                    },
                );
                line += row.3;
                for child in group.translations {
                    let source = &session.docs[child].source;
                    let status = if source.draft().is_some() {
                        self.t("Draft", "Entwurf", "Adumbrātiō")
                    } else {
                        ""
                    };
                    if let Some(p) = source.package() {
                        line = self.translation_link(area, line, &p.meta, Shelf(child), status);
                    }
                }
                line += 1.;
                if line < area.1 || row.1 >= area.1 + area.3 {
                    continue;
                }
                if self.clipped_hit(row, area, Shelf(id)) {
                    self.c.fill(row, 0., 0xf4ecdc);
                }
                let open = session
                    .windows
                    .iter()
                    .any(|w| (w.kind == Reader && w.doc == id) || w.resource == Some(id));
                self.c.fill(
                    Rect(l, row.1 + 8., 2., 48.),
                    0.,
                    if open { RED } else { LINE },
                );
                self.c.clip(Rect(l + 11., area.1, area.2 - 36., area.3));
                self.c
                    .text(Roman, 17., l + 13., row.1 + 25., &item.title, INK);
                let detail = if let Some(p) = item.source.package() {
                    format!(
                        "{}  ·  {}  ·  {}{}",
                        self.direction(&p.meta),
                        p.meta.translator.as_ref().unwrap_or(&p.meta.author),
                        self.kind_name(p.meta.kind),
                        if item.source.draft().is_some() {
                            "  ·  Local draft"
                        } else {
                            ""
                        }
                    )
                } else {
                    format!(
                        "{}  ·  {} {}",
                        self.t("Plain text", "Text", "Textus"),
                        item.words.len(),
                        self.t("words", "Wörter", "verba")
                    )
                };
                self.c
                    .text(UiFont, 12., l + 13., row.1 + 47., &detail, FAINT);
                self.c.clip(area);
                self.c
                    .icon(AHEAD, right - 20., row.1 + 25., 16., 1.6, FAINT);
                self.c.fill(Rect(l, line - 1., area.2, 1.), 0., LINE);
            }
        }
        self.c.unclip();
        let limit = (line - start - area.3 + 6.).max(0.);
        if limit > 0. {
            let thumb = (area.3 * area.3 / (area.3 + limit)).max(12.);
            self.c.fill(
                Rect(
                    right + 8.,
                    area.1 + (area.3 - thumb) * (page.scroll / limit).min(1.),
                    2.,
                    thumb,
                ),
                0.,
                LINE,
            );
        }
        let fy = y + h - 46.;
        self.c.fill(Rect(l, fy - 8., area.2, 1.), 0., LINE);
        let actions = if let Some(actions) = catalog_actions {
            actions
        } else if let Some(id) = page.doc {
            let dictionary = session.docs[id]
                .source
                .package()
                .is_some_and(|p| Dictionary.accepts(p) || Grammar.accepts(p));
            let read = if dictionary {
                self.t("Open", "Öffnen", "Aperī")
            } else if page.chapter.is_none() && session.position(id) > 0 {
                self.t("Resume", "Weiterlesen", "Perge")
            } else {
                self.t("Read", "Lesen", "Lege")
            };
            [
                (
                    Read(true),
                    if dictionary {
                        self.t("New window", "Neues Fenster", "Fenestra nova")
                    } else {
                        self.t("New reader", "Neuer Leser", "Novus liber")
                    }
                    .to_owned(),
                ),
                (Read(false), format!("{read} {place}")),
            ]
        } else {
            [
                if page.section() == Resource::Book {
                    (
                        File,
                        self.t("Open text…", "Text öffnen…", "Textum aperī…")
                            .to_owned(),
                    )
                } else {
                    (
                        FindResources(page.section()),
                        self.tab_name(Destination::Discover).to_owned(),
                    )
                },
                (
                    AddPackage,
                    self.t("Add package…", "Paket hinzufügen…", "Librum adde…")
                        .to_owned(),
                ),
            ]
        };
        if !session.issues.is_empty() {
            let issue = Rect(right - 119., sy - 13., 97., 26.);
            if self.hit(issue, Issues) {
                self.c.fill(issue, 0., SELECT);
            }
            self.c.center(
                UiFont,
                12.,
                right - 70.,
                sy + 5.,
                &format!(
                    "!  {} {}",
                    session.issues.len(),
                    self.t("issues", "Fehler", "errores")
                ),
                RED,
            );
        }
        let listing = page.destination != Destination::Mine && page.listing.is_none();
        for (n, (action, label)) in actions.into_iter().enumerate() {
            if listing {
                break;
            }
            let width = (area.2 - 10.) / 2.;
            let target = Rect(l + n as f32 * (width + 10.), fy, width, 32.);
            let hot = self.hit(target, action);
            self.c.fill(
                target,
                0.,
                match (n, hot) {
                    (0, true) => SELECT,
                    (0, false) => 0xeee9df,
                    (_, true) => RED,
                    _ => INK,
                },
            );
            self.c.clip(target);
            self.c.center(
                UiFont,
                13.,
                target.0 + width / 2.,
                fy + 21.,
                &label,
                if n == 0 { INK } else { PAPER },
            );
            self.c.unclip();
        }
        if !focus {
            self.hit(Rect(x + w - 19., y + h - 19., 19., 19.), Resize);
            if hover {
                self.c.icon(GRIP, x + w - 20., y + h - 20., 13., 1.3, FAINT);
            }
        }
        limit
    }

    fn clipped_hit(&mut self, rect: Rect, area: Rect, action: Action) -> bool {
        let top = rect.1.max(area.1);
        let end = (rect.1 + rect.3).min(area.1 + area.3);
        end > top && self.hit(Rect(rect.0, top, rect.2, end - top), action)
    }
    fn panel(
        &mut self,
        win: &mut Window,
        doc: Option<&Document>,
        show_language: bool,
        r: Rect,
        active: bool,
        focus: bool,
    ) {
        let Rect(x, y, w, h) = r;
        let reader = win.kind == Reader;
        let hover = self.hit(r, Raise);
        self.hit(Rect(x, y, w, 39.), Move);
        self.skin.page(self.c, r, active);
        let left = x + 22.;
        let right = x + w - 15.;
        let edition;
        let title = match win.kind {
            Reader
                if doc
                    .unwrap()
                    .source
                    .package()
                    .is_some_and(|p| p.meta.kind == Resource::Translation) =>
            {
                let doc = doc.unwrap();
                edition = doc.display_title();
                &edition
            }
            Reader => doc.unwrap().title.as_str(),
            Books | News | Notebook => unreachable!(),
            Dictionary | Grammar if show_language && doc.is_some() => {
                edition = self.reference_name(doc.unwrap());
                &edition
            }
            Dictionary | Grammar => doc.map_or_else(|| self.name(win.kind), |d| d.title.as_str()),
        };
        let indexed = reader && doc.is_some_and(|d| d.source.volume().is_some());
        let tools = match (indexed, reader, hover) {
            (true, _, _) => 206.,
            (_, true, true) => 93.,
            (_, false, true) => 162.,
            _ => 0.,
        };
        let title_width = w - 46. - tools;
        self.c.clip(Rect(left, y + 2., title_width, 35.));
        if !reader {
            let r = Rect(left - 6., y + 5., 26., 30.);
            if self.hit(r, Menu(7)) {
                self.c.fill(r, 0., SELECT)
            }
            self.c.icon(CHEV, left, y + 13., 14., 1.5, BLUE);
        }
        let inset = if reader { 0. } else { 19. };
        let room = title_width - inset;
        let short;
        let title = if self.c.width(Italic, 15., title) > room {
            let mut used = self.c.width(Italic, 15., "…");
            let end = title
                .grapheme_indices(true)
                .find(|(_, cluster)| {
                    used += self.c.width(Italic, 15., cluster);
                    used > room
                })
                .map_or(title.len(), |(i, _)| i);
            short = format!("{}…", title[..end].trim_end());
            &short
        } else {
            title
        };
        self.c.text(Italic, 15., left + inset, y + 26., title, INK);
        self.c.unclip();
        self.c.fill(Rect(left, y + 37., w - 44., 1.), 0., LINE);
        let cy = y + 20.;
        if hover {
            self.button(Close, right - 8., cy, CLOSE);
            self.button(Duplicate, right - 36., cy, WINDOWS);
            if reader {
                self.button(Focus, right - 64., cy, FULL)
            } else {
                // Type size, the current entry and window management are separate groups.
                self.type_buttons(right - 145., cy, win.zoom);
                for dx in [96., 56.] {
                    self.c.fill(Rect(right - dx, cy - 8., 1., 16.), 0., LINE);
                }
            }
        }
        let mut snapshot = None;
        let mut top = 43.;
        if !reader {
            let sy = y + 55.;
            let grammar = win.kind == Grammar;
            let guide = win.topic.is_some();
            let topics = doc
                .and_then(|d| d.source.package())
                .map_or(&[][..], |p| p.topics.as_slice());
            let end = right - 14.;
            let component = doc.and_then(|d| d.source.package()?.component.as_ref());
            if let Some(tool) = component {
                if let Some(n) = win.topic
                    && win.topic_filter.is_empty()
                    && !win.no_topic
                    && let Some(&(_, offset)) = tool.sections.get(n)
                {
                    let link = Rect(end - 88., sy - 13., 80., 26.);
                    if self.hit(link, CourseSource(offset)) {
                        self.c.fill(link, 0., SELECT)
                    }
                    self.c.center(
                        UiFont,
                        13.,
                        end - 48.,
                        sy + 4.,
                        self.t("Source ›", "Quelle ›", "Fōns ›"),
                        BLUE,
                    );
                }
            } else if grammar && !topics.is_empty() {
                let mode = if guide {
                    self.t("Forms", "Formen", "Fōrmae")
                } else {
                    self.t("Guide", "Handbuch", "Liber")
                };
                let mode_hit = Rect(end - 88., sy - 13., 66., 26.);
                if self.hit(
                    mode_hit,
                    Guide(if guide { None } else { Some(win.last_topic) }),
                ) {
                    self.c.fill(mode_hit, 0., SELECT)
                }
                self.c.center(UiFont, 13., end - 55., sy + 4., mode, RED)
            }
            if guide && !win.topic_filter.is_empty() {
                self.button(ClearTopics, end, sy, CLOSE);
            }
            for (delta, cx, icon, enabled) in [
                (-1, x + 28., BACK, win.position > 0),
                (1, x + 55., AHEAD, win.position + 1 < win.history.len()),
            ] {
                if let Some(n) = win.topic {
                    let dest = (n as i32 + delta).rem_euclid(topics.len().max(1) as i32) as usize;
                    self.button(Guide(Some(dest)), cx, sy, icon)
                } else if enabled {
                    self.button(History(delta), cx, sy, icon)
                } else {
                    self.c.icon(icon, cx - 8., sy - 8., 16., 1.6, 0xbbb4aa)
                }
            }
            if let Some(n) = win.topic {
                let value = if win.no_topic {
                    ""
                } else if win.topic_filter.is_empty() {
                    topics.get(n).map_or("", |t| t.label.as_str())
                } else {
                    &win.topic_filter
                };
                self.search_field(Rect(x + 70., sy - 13., w - 230., 26.), TopicSearch, value);
                self.button(Menu(8), x + w - 145., sy, CHEV);
            } else {
                let width = w - if grammar { 196. } else { 125. };
                self.search_field(Rect(x + 72., sy - 13., width, 26.), Search, win.query());
            }
            top = 73.;
        }
        let bottom = if reader { 43. } else { 14. };
        let body = Rect(x + 9., y + top, w - 18., h - top - bottom);
        self.c.clip(body);
        let start = body.1 - win.scroll;
        if !reader {
            self.reference_paint = reference_selection::ReferencePaint {
                selected: win.selection.range,
                area: body,
                ..Default::default()
            };
        }
        let end = if reader {
            self.reader(win, doc.unwrap(), body, start)
        } else if let Some(n) = win.topic {
            let topics = doc
                .and_then(|d| d.source.package())
                .map_or(&[][..], |p| p.topics.as_slice());
            if win.no_topic {
                wrapped(
                    self.c,
                    self.t(
                        "This lesson has no entry here.",
                        "Für diese Lektion gibt es keinen Eintrag.",
                        "Nihil ad hanc lectiōnem.",
                    ),
                    body.0 + 13.,
                    start + 24.,
                    body.2 - 26.,
                    16.,
                    FAINT,
                )
            } else if let Some(hits) = &win.topic_hits {
                self.topic_results(topics, hits, body, start, win.zoom)
            } else if let Some(topic) = topics.get(n) {
                snapshot = Some(Extract(0, None));
                self.guide(topic, win.zoom, body, start)
            } else {
                start
            }
        } else if win.kind == Grammar && win.resource.is_some() && !win.morphology {
            let r = Rect(body.0 + 10., body.1 + 10., body.2 - 20., 30.);
            if self.clipped_hit(r, body, FindResources(Resource::Dictionary)) {
                self.c.fill(r, 0., SELECT)
            }
            wrapped(
                self.c,
                self.t(
                    "Install a dictionary with forms…",
                    "Wörterbuch mit Formen installieren…",
                    "Lexicon īnstallā…",
                ),
                r.0 + 5.,
                r.1 + 20.,
                r.2 - 10.,
                15.,
                BLUE,
            )
        } else if win.resource.is_none() && (win.kind == Dictionary || !win.morphology) {
            let r = Rect(body.0 + 9., body.1 + 10., body.2 - 18., 31.);
            if self.clipped_hit(r, body, FindResources(win.kind.resource())) {
                self.c.fill(r, 0., SELECT)
            }
            self.c.text(
                UiFont,
                14.,
                r.0 + 8.,
                r.1 + 21.,
                &format!(
                    "{}  ·  {}  ›",
                    self.tab_name(Destination::Discover),
                    self.category_name(win.kind.resource())
                ),
                BLUE,
            );
            r.1 + 36.
        } else {
            self.reference(win, body, start, &mut snapshot)
        };
        self.c.unclip();
        if !reader {
            win.selection.text = std::mem::take(&mut self.reference_paint.text);
            if std::mem::take(&mut win.selection.reveal)
                && let Some(y) = self.reference_paint.reveal
            {
                win.scroll = (win.scroll + y - 6.).max(0.);
            }
        }
        if hover && !reader {
            if let Some(action) = snapshot {
                self.button(action, right - 76., cy, STICKY);
            } else {
                self.c.icon(STICKY, right - 84., cy - 8., 16., 1.6, LINE);
            }
        }
        win.limit = (end - start - body.3).max(0.);
        if win.limit > 0. {
            let thumb = (body.3 * body.3 / (body.3 + win.limit)).max(12.);
            self.c.fill(
                Rect(
                    x + w - 12.,
                    body.1 + (body.3 - thumb) * win.scroll / win.limit,
                    2.,
                    thumb,
                ),
                0.,
                0xb8afa4,
            );
        }
        if reader && let Some(v) = doc.unwrap().source.volume() {
            let n = v.chapter_at(win.top.unwrap_or(0));
            let cx = right - 146.;
            if n > 0 {
                self.button(Turn(-1), cx - 44., cy, BACK);
            }
            if n + 1 < v.chapters.len() {
                self.button(Turn(1), cx + 44., cy, AHEAD);
            }
            let button = Rect(cx - 29., cy - 13., 58., 26.);
            if self.hit(button, Contents) {
                self.c.fill(button, 0., SELECT);
            }
            self.c
                .center(Roman, 13., cx, cy + 5., &v.chapters[n].label, RED);
        }
        if !focus {
            self.hit(Rect(x + w - 19., y + h - 19., 19., 19.), Resize);
            if hover {
                self.c.icon(GRIP, x + w - 20., y + h - 20., 13., 1.3, FAINT)
            }
        }
        if reader {
            let doc = doc.unwrap();
            let by = y + h - 24.;
            if hover {
                self.type_buttons(x + 29., by, win.zoom);
                if w >= 380. || doc.source.draft().is_none() {
                    self.button(QuoteSlip, right - 109., by, STICKY);
                }
                self.button(Copy, right - 37., by, COPY);
            }
            if !doc.notes.is_empty() {
                self.button(NextNote, x + 116., by, NOTE);
                self.c.text(
                    UiFont,
                    12.,
                    x + 128.,
                    by + 4.,
                    &doc.notes.len().to_string(),
                    BLUE,
                );
            }
            if hover || win.linked {
                if win.linked {
                    self.c.fill(
                        Rect(x + 151., by - 13., 27., 26.),
                        0.,
                        if win.unmatched { 0xf5c6bc } else { SELECT },
                    );
                }
                self.button(Link, x + 164., by, LINK);
            }
            if doc.source.draft().is_some() {
                self.button(
                    Author(Some(win.doc)),
                    x + 195.,
                    by,
                    "M4 4H20V20H4ZM8 9H16M8 13H16",
                );
                if let Some(draft) = doc.source.draft()
                    && draft.meta.kind != Resource::Translation
                    && doc.source.volume().is_none()
                {
                    self.button(Passage(draft.rows.len()), x + 224., by, PLUS);
                }
            }
            // The pencil stays available even with the mouse outside the book.
            self.button(Annotate, right - 73., by, PENCIL);
            if w > 390.
                && let Some(idx) = win.span.and_then(|span| doc.note(span))
            {
                let field = Rect(x + 245., by - 14., (w - 390.).max(0.), 28.);
                if self.hit(field, Annotate) {
                    self.c.fill(field, 0., SELECT)
                }
                self.c.clip(field);
                self.c.text(
                    Italic,
                    14.,
                    field.0 + 1.,
                    by + 5.,
                    &doc.notes[idx].text,
                    BLUE,
                );
                self.c.unclip();
            }
        }
    }

    fn guide(&mut self, t: &crate::study::Topic, zoom: i32, body: Rect, start: f32) -> f32 {
        let fs = 16. + zoom as f32;
        let x = body.0 + 13.;
        let w = body.2 - 26.;
        let title = t.title.trim_end_matches('.');
        let heading = |line: &str| line.trim_end_matches('.').eq_ignore_ascii_case(title);
        let mut y = start + fs + 5.;
        // Bennett's section labels sometimes quote the first words of the text.
        if !t.title.ends_with('…') && !t.body.lines().take(4).any(heading) {
            y = self.reference_line(&t.title, x, y, w, fs + 1., RED);
        }
        let mut offset = 0;
        for line in t.body.lines() {
            let style = LineStyle {
                bold: &t.bold,
                offset,
            };
            offset += line.len() + 1;
            if let Some((_, table)) = t.tables.iter().find(|(at, _)| *at == style.offset) {
                let grid = Grid::new(self.c, table, w - 9., fs);
                let top = y - fs + 6.;
                self.table_grip(table, Rect(x + 9., top, w - 9., grid.height), body, 0.);
                self.grid(&grid, x + 9., top, tables::Surface::Guide);
                y += grid.height + 10.;
            } else if heading(line) {
                y = self.reference_line(&t.title, x, y, w, fs + 1., RED);
            } else if line.contains(" | ") {
                let cells: Vec<_> = line.split(" | ").collect();
                let first = if cells.len() == 2 {
                    w * 0.31
                } else {
                    w / cells.len() as f32
                };
                let width = (w - first) / (cells.len() - 1) as f32;
                if width < 65. {
                    y = self.reference_line(
                        &line.replace(" | ", "  ·  "),
                        x,
                        y + 4.,
                        w,
                        fs - 1.,
                        INK,
                    );
                    continue;
                }
                let mut bottom = y;
                for (col, cell) in cells.iter().enumerate() {
                    if col > 0 {
                        self.reference_token(Rect::default(), "·");
                    }
                    let (left, span, color) = if col == 0 {
                        (x, first, BLUE)
                    } else {
                        (x + first + (col - 1) as f32 * width, width, INK)
                    };
                    bottom = bottom.max(self.reference_line(
                        cell,
                        left,
                        y + 3.,
                        span - 5.,
                        fs - 1.,
                        color,
                    ));
                }
                y = bottom;
            } else {
                y = self.styled_reference(line, Rect(x, y + 5., w, fs), INK, style);
            }
        }
        y
    }
    fn slip(&mut self, i: usize, v: &mut Slip, editing: bool, drop: bool, confirm: bool) {
        let mark = (self.hits.len(), self.c.quads.len(), v.scroll);
        let height = self.slip_page(i, v, editing, drop, confirm);
        // Measure a newly clipped layout once, including its wrapped citation
        // and writing space. Resizing after that belongs to the reader.
        let fit = std::mem::take(&mut v.size_to_content);
        if fit {
            v.rect.3 = height.ceil().min(520.);
            v.fit(self.c.size.map(|n| n as f32 / self.c.scale));
        }
        if fit || mark.2 != v.scroll {
            self.hits.truncate(mark.0);
            self.c.quads.truncate(mark.1);
            self.slip_page(i, v, editing, drop, confirm);
        }
    }
    fn slip_page(
        &mut self,
        i: usize,
        v: &mut Slip,
        editing: bool,
        drop: bool,
        confirm: bool,
    ) -> f32 {
        let Rect(x, y, w, h) = v.rect;
        let hover = self.hit(v.rect, MoveSlip(i));
        let clip = self.hit(v.clip_rect(), MoveSlip(i));
        self.skin.slip(self.c, v.rect);
        self.skin.paperclip(self.c, v.clip_rect());
        let body = Rect(x + 13., y + Slip::HEADER, w - 26., h - Slip::HEADER - 7.);
        self.c.clip(body);
        let start = body.1 - v.scroll;
        let mut end = self.page(
            &mut v.view,
            &v.page,
            body,
            start,
            15.,
            notebook::PageSurface {
                slip: Some(i),
                editing,
                drop,
            },
        );
        if let Some(table) = &v.table {
            let left = x + 18.;
            let a = x + w * 0.47;
            let b = x + w * 0.8;
            self.c.fill(Rect(left, end + 1., w - 36., 1.), 0., LINE);
            let q = latin::key(&v.query);
            for (n, row) in table.as_chunks::<2>().0.iter().enumerate() {
                let line = end + 20. + n as f32 * 21.;
                let row_label = if table.len() == 6 {
                    ["1.", "2.", "3."][n]
                } else {
                    CASES[n]
                };
                self.c.text(Roman, 13., left, line, row_label, FAINT);
                for (form, cx) in row.iter().zip([a, b]) {
                    if latin::key(form) == q {
                        self.c
                            .fill(Rect(cx - 34., line - 14., 68., 18.), 0., 0xf5d48e)
                    }
                    let mut fs = 14.;
                    while fs > 9. && self.c.width(Roman, fs, form) > w * 0.29 {
                        fs -= 1.
                    }
                    self.c.center(
                        Roman,
                        fs,
                        cx,
                        line,
                        if form.is_empty() { "–" } else { form },
                        INK,
                    );
                }
            }

            end += table.len() as f32 * 10.5 + 4.;
        }
        self.c.unclip();
        v.limit = (end - start - body.3 + 2.).max(0.);
        if std::mem::take(&mut v.reveal)
            && let Some((row, _)) = v.view.caret()
        {
            if row == 0 {
                v.scroll = 0.;
            } else {
                let cy = v.view.rows[row].y;
                v.scroll += cy - cy.clamp(body.1 + 12., body.1 + body.3 - 12.);
            }
        }
        v.scroll = v.scroll.clamp(0., v.limit);
        if v.limit > 0. {
            self.c.fill(
                Rect(
                    x + w - 6.,
                    body.1 + (body.3 - 30.) * v.scroll / v.limit,
                    2.,
                    15.,
                ),
                0.,
                LINE,
            );
        }
        let top = self.hit(Rect(x + 35., y, w - 73., 8.), ResizeSlipTop(i));
        let grip = self.hit(Rect(x + w - 19., y + h - 19., 19., 19.), ResizeSlip(i));
        if drop {
            for yy in [y, y + h - 2.] {
                self.c.fill(Rect(x, yy, w, 2.), 0., BLUE);
            }
            for xx in [x, x + w - 2.] {
                self.c.fill(Rect(xx, y, 2., h), 0., BLUE);
            }
        } else if confirm {
            let remove = self.t("Delete", "Löschen", "Dēlē");
            let keep = self.t("Keep", "Behalten", "Servā");
            for (label, action, offset, color) in [
                (keep, KeepSlip, 125., BLUE),
                (remove, RemoveSlip(i), 63., RED),
            ] {
                let area = Rect(x + w - offset, y + 1., 61., 23.);
                if self.hit(area, action) {
                    self.c.fill(area, 0., 0xf5d48e);
                }
                self.c
                    .center(UiFont, 12., area.0 + 30., area.1 + 16., label, color);
            }
        } else if hover || clip {
            self.button(CloseSlip(i), x + w - 16., y + 13., CLOSE);
            if top {
                self.c
                    .fill(Rect(x + w * 0.5 - 14., y + 3., 28., 2.), 1., FAINT);
            }
            self.c.icon(
                GRIP,
                x + w - 16.,
                y + h - 16.,
                13.,
                1.3,
                if grip { INK } else { FAINT },
            );
        }
        end - start + Slip::HEADER + 12.
    }
    fn citation(&mut self, text: &str, rect: Rect) {
        let Rect(x, y, w, h) = rect;
        let hot = self.hit(rect, CopyReference);
        self.c.fill(rect, 0., if hot { SELECT } else { PAPER });
        self.c.fill(Rect(x, y, w, 1.), 0., LINE);
        self.c.fill(Rect(x + w - 1., y, 1., h), 0., LINE);
        self.c.icon(LINK, x + 11., y + 9., 16., 1.7, INK);
        self.c.clip(Rect(x + 37., y, w - 72., h));
        self.c.text(Roman, 13., x + 38., y + 22., text, INK);
        self.c.unclip();
        self.c.icon(COPY, x + w - 27., y + 9., 16., 1.6, INK);
    }
    fn reader(&mut self, win: &mut Window, doc: &Document, body: Rect, original_start: f32) -> f32 {
        let cx = body.0 + body.2 * 0.5;
        let volume = doc.source.volume();
        let extra = if volume.is_some() { 24. } else { 0. };
        let measure = (body.2 - 51. - extra).min(940.);
        let left = cx - measure * 0.5 + extra * 0.5;
        let size = 18. + win.zoom as f32 * 1.5;
        let line = size * 1.42;
        let alignment = doc.alignment().filter(|_| win.linked);
        if win.layout.width != measure
            || win.layout.size != size
            || win.layout.aligned != alignment.is_some()
        {
            win.layout.aligned = alignment.is_some();
            if win.jump.is_none() && !win.reveal {
                win.jump = win.top;
            }
            typeset(self.c, doc, &mut win.layout, measure, size);
        }
        let layout = &win.layout;
        if let Some(pos) = win.jump.take() {
            let i = layout.items.partition_point(|(p, _, _)| p.end <= pos);
            if let Some((_, rect, _)) = layout.items.get(i) {
                let dy = doc
                    .table_at(pos)
                    .and_then(|t| Grid::new(self.c, t, measure, size).word_top(pos))
                    .unwrap_or(0.);
                win.scroll = (rect.1 + dy - 10.).max(0.);
            }
        }
        let start = body.1 - win.scroll;
        let visible = layout
            .items
            .partition_point(|(_, r, _)| r.1 + r.3 < win.scroll);
        win.top = layout.items.get(visible).map(|(s, _, _)| s.start);

        let first = layout
            .items
            .partition_point(|(_, r, _)| start + r.1 + r.3 < body.1);
        let last = layout
            .items
            .partition_point(|(_, r, _)| start + r.1 + size * 1.21 <= body.1 + body.3);
        if win.reveal {
            if let Some(s) = win.span {
                let index = layout.items.partition_point(|(p, _, _)| p.end <= s.start);
                if let Some((_, r, _)) = layout.items.get(index) {
                    let dy = doc
                        .table_at(s.start)
                        .and_then(|t| Grid::new(self.c, t, measure, size).word_top(s.start))
                        .unwrap_or(0.);
                    let y = r.1 + dy;
                    if y < win.scroll || y + size * 1.31 > win.scroll + body.3 {
                        win.scroll = (y - body.3 * 0.25).max(0.);
                    }
                }
            }
            win.reveal = false
        }
        let mut highlight = SelectionRun::default();
        for &(span, Rect(dx, dy, width, h), isword) in &layout.items[first..last] {
            let x = left + dx;
            let y = start + dy;
            let r = Rect(x - 1., y, width + 2., h);
            let top = y.max(body.1);
            let bottom = (y + h).min(body.1 + body.3);
            if dx == 0.
                && let Some(segment) = alignment
                    .and_then(|map| map.at(span.start))
                    .filter(|seg| seg.start == span.start)
            {
                let r = Rect(left - 46., top, 45., bottom - top);
                if self.hit(r, AlignSection(span.start)) {
                    self.c.fill(r, 0., SELECT);
                }
                self.c
                    .text(Roman, 11., left - 44., y + size, &segment.label, BLUE);
                if segment.start != segment.original {
                    self.c
                        .fill(Rect(left - 49., y + size - 5., 3., 3.), 1.5, BLUE);
                }
            } else if dx == 0.
                && let Ok(n) = doc.paragraphs.binary_search(&span.start)
            {
                if let Some(draft) = doc.source.draft() {
                    let width = if volume.is_some() { 45. } else { 24. };
                    let r = Rect(left - width - 1., top, width, bottom - top);
                    if self.hit(r, Passage(n)) {
                        self.c.fill(r, 0., SELECT);
                    }
                    let label = draft.rows[n]
                        .address
                        .clone()
                        .unwrap_or_else(|| format!("{}.", n + 1));
                    self.c.text(
                        Roman,
                        11.,
                        left - width,
                        y + size,
                        &label,
                        if draft.rows[n].text.is_empty() {
                            RED
                        } else {
                            BLUE
                        },
                    );
                } else if let Some(v) = volume {
                    if win.layout.peer.is_some() {
                        let r = Rect(left - 46., top, 45., bottom - top);
                        if self.hit(r, AlignSection(span.start)) {
                            self.c.fill(r, 0., SELECT);
                        }
                    }
                    self.c.text(
                        Roman,
                        11.,
                        left - 44.,
                        y + size,
                        &doc.source
                            .package()
                            .unwrap()
                            .meta
                            .section_label(&v.sections[n]),
                        RED,
                    );
                } else {
                    self.c.text(
                        Roman,
                        12.,
                        left - 21.,
                        y + size,
                        &format!("{}.", n + 1),
                        RED,
                    );
                }
            }
            if let Some(draft) = doc.source.draft()
                && dx == 0.
                && let Ok(n) = doc.paragraphs.binary_search(&span.start)
                && draft.rows[n].text.is_empty()
            {
                let r = Rect(x, top, measure, bottom - top);
                if self.hit(r, Passage(n)) {
                    self.c.fill(r, 0., 0xf3ead9);
                }
                self.c.text(
                    Italic,
                    15.,
                    x,
                    y + size,
                    self.t("Write…", "Schreiben…", "Scrībe…"),
                    FAINT,
                );
                continue;
            }
            if let Some(table) = doc.table_at(span.start) {
                let grid = Grid::new(self.c, table, measure, size);
                if y < body.1 && win.top == Some(span.start) {
                    win.top = grid.first_visible(body.1 - y).or(win.top);
                }
                self.table_grip(table, Rect(x, y, measure, h), body, size + 3.);
                self.grid(&grid, x, y, tables::Surface::Reader(win, doc, body, table));
                continue;
            }
            let over = isword && self.hit(Rect(x, top, width, bottom - top), Word(span));
            if win
                .span
                .is_some_and(|s| s.start <= span.start && s.end >= span.end)
            {
                self.c.fill(highlight.join(r), 0., SELECT)
            } else if over {
                self.c.fill(r, 0., 0xf0eae0)
            }
            let text = doc.slice(span);
            if !text.is_empty() {
                LineStyle::reader(doc, span.start).draw(self.c, text, size, x, y + size, INK);
            }
            for (i, a) in doc.notes.iter().enumerate() {
                if a.span.start < span.end && a.span.end > span.start {
                    self.c.fill(Rect(x, y + size + 4., width, 1.5), 0., BLUE);
                    if a.span.start == span.start {
                        let note = Rect(
                            if volume.is_some() {
                                body.0 + body.2 - 29.
                            } else {
                                left - 25.
                            },
                            y + 1.,
                            23.,
                            22.,
                        );
                        self.c.fill(note, 0., PAPER);
                        if self.hit(Rect(note.0, top, 23., bottom - top), Note(i)) {
                            self.c.fill(note, 0., SELECT)
                        }
                        self.c.icon(NOTE, note.0 + 2., note.1 + 2., 18., 1.8, BLUE)
                    }
                }
            }
        }
        // Even a short final chapter can align with the top of the reader.
        original_start
            + layout.height
            + if win.layout.peer.is_some() {
                body.3 - 24.
            } else if volume.is_some() || win.linked || doc.source.draft().is_some() {
                body.3 - line - 10.
            } else {
                line
            }
    }

    fn reference(
        &mut self,
        win: &Window,
        body: Rect,
        start: f32,
        snapshot: &mut Option<Action>,
    ) -> f32 {
        let x = body.0 + 14.;
        let w = body.2 - 28.;
        let mut y = start + 3.;
        let grammar = win.kind == Grammar;
        let fs = 16. + win.zoom as f32;
        if win.results().is_empty() {
            let text = if win.query().is_empty() {
                "Select a word or use the search field."
            } else {
                "No match in this index. Try the headword."
            };
            return wrapped(self.c, text, x, y + 20., w, 16., FAINT) - 10.;
        }
        for (idx, m) in win.results().iter().enumerate() {
            if idx > 0 {
                self.c.fill(Rect(x, y, w, 1.), 0., LINE);
                y += 14.
            }
            self.reference_paint.index = idx;
            let size = fs + 1.;
            // The title bar acts on the entry at the top of the viewport.
            // Other visible results have their own note button.
            let current = y <= body.1 + 8.;
            if current {
                *snapshot = Some(Extract(idx, None));
            }
            let kind_width = self.c.width(Italic, 14., m.kind) + if current { 2. } else { 30. };
            let cy = y + size - 5.;
            if !current && cy >= body.1 && cy < body.1 + body.3 {
                let top = (cy - 13.).max(body.1);
                let bottom = (cy + 13.).min(body.1 + body.3);
                let target = Rect(x + w - 25., top, 26., bottom - top);
                if self.hit(target, Extract(idx, None)) {
                    self.c.fill(target, 0., SELECT)
                }
                self.c.icon(STICKY, x + w - 20., cy - 8., 16., 1.6, FAINT);
            }
            let head = LineStyle {
                bold: &m.head_bold,
                offset: 0,
            };
            let mut head_size = size;
            while head_size > 12. && head.width(self.c, &m.head, head_size) > w - kind_width - 15. {
                head_size -= 1.
            }
            if idx == 0 {
                let width = head.width(self.c, &m.head, head_size);
                self.c.fill(
                    Rect(x - 2., y + size - head_size, width + 5., head_size + 4.),
                    0.,
                    SELECT,
                )
            }
            let width = head.width(self.c, &m.head, head_size);
            self.reference_token(
                Rect(x, y + size - head_size, width, head_size + 4.),
                &m.head,
            );
            head.draw(self.c, &m.head, head_size, x, y + size, INK);
            self.c
                .text(Italic, 14., x + w - kind_width, y + size, m.kind, FAINT);
            y += size + fs + 9.;
            if !grammar {
                y = self.styled_reference(
                    &m.definition,
                    Rect(x, y, w, fs),
                    INK,
                    LineStyle {
                        bold: &m.bold,
                        offset: 0,
                    },
                ) + 5.;
                if let Some((offset, listed)) = m.origin {
                    let mut left = x;
                    let mut links =
                        vec![(self.t("Source ›", "Quelle ›", "Fōns ›").to_owned(), offset)];
                    if let Some((n, at)) = listed {
                        links.push((
                            format!(
                                "{} {n} ›",
                                self.t("Listed in lesson", "In Lektion", "Lectiō")
                            ),
                            at,
                        ));
                    }
                    for (label, pos) in links {
                        let width = self.c.width(UiFont, 13., &label) + 10.;
                        let r = Rect(left - 5., y - 10., width, 23.);
                        if self.clipped_hit(r, body, CourseSource(pos)) {
                            self.c.fill(r, 0., SELECT)
                        }
                        self.c.text(UiFont, 13., left, y + 6., &label, BLUE);
                        left += width + 10.;
                    }
                    y += 26.;
                }
            } else {
                for desc in &m.analyses {
                    y = if win.resource.is_some() {
                        self.analysis(desc, body, y, fs - 1.)
                    } else {
                        self.reference_line(desc, x, y, w, fs - 1., INK)
                    };
                }
                if m.analyses.is_empty() {
                    y = wrapped(self.c, "No inflection listed.", x, y, w, 15., FAINT);
                }
                let q = latin::key(win.query());
                let tables = m.forms.iter().map(|t| (0, "", t.as_slice())).chain(
                    m.verbs
                        .iter()
                        .enumerate()
                        .map(|(i, (title, t))| (i + 1, title.as_str(), t.as_slice())),
                );
                for (table, label, cells) in tables {
                    if table > 0 && y - fs <= body.1 + 8. {
                        *snapshot = Some(Extract(idx, Some(table - 1)));
                    }
                    if !label.is_empty() {
                        y = self.reference_line(label, x, y + 4., w, fs, RED);
                    }
                    let row_h = (fs + 7.).clamp(21., 30.);
                    let middle = x + w * 0.46;
                    let right = x + w * 0.82;
                    self.c.center(
                        UiFont,
                        12.,
                        middle,
                        y,
                        self.t("Singular", "Singular", "Singulāris"),
                        FAINT,
                    );
                    self.c.center(
                        UiFont,
                        12.,
                        right,
                        y,
                        self.t("Plural", "Plural", "Plūrālis"),
                        FAINT,
                    );
                    y += 8.;
                    self.c.fill(Rect(x, y, w, 1.), 0., LINE);
                    for (i, row) in cells.as_chunks::<2>().0.iter().enumerate() {
                        let name = if table == 0 {
                            CASES[i]
                        } else {
                            ["1.", "2.", "3."][i]
                        };
                        self.c
                            .text(UiFont, 13., x, y + row_h * 0.5 + 5., name, FAINT);
                        for (col, (form, cx)) in row.iter().zip([middle, right]).enumerate() {
                            let r = Rect(cx - w * 0.176, y + 1., w * 0.352, row_h - 2.);
                            if !form.is_empty() {
                                self.reference_token(r, form);
                                let over =
                                    self.clipped_hit(r, body, FormCell(idx, table, 2 * i + col));
                                if over || latin::key(form) == q {
                                    self.c.fill(r, 0., if over { 0xefd697 } else { SELECT });
                                }
                            }
                            let mut font = fs;
                            while font > 10. && self.c.width(Roman, font, form) > r.2 {
                                font -= 1.
                            }
                            self.c.center(
                                Roman,
                                font,
                                cx,
                                y + row_h * 0.5 + 5.,
                                if form.is_empty() { "–" } else { form },
                                INK,
                            );
                        }
                        y += row_h;
                    }
                    y += 18.;
                }
                y += 8.;
            }
        }
        y
    }
    fn editor(&mut self, editor: &Editor, session: &Session, [width, height]: [f32; 2]) {
        let w = 515.;
        let h = 220.;
        let x = (width - w) / 2.;
        let y = (height - h) / 2.;
        self.skin.popup(self.c, Rect(x, y, w, h));
        let mut existing = false;
        let title = match editor.purpose {
            Edit::DeskName(new) => {
                if editor.invalid {
                    self.c.text(
                        UiFont,
                        14.,
                        x + 24.,
                        y + 68.,
                        self.t(
                            "Choose a unique Desk name",
                            "Eindeutigen Namen wählen",
                            "Aliud nōmen ēlige",
                        ),
                        RED,
                    );
                }
                if new {
                    self.t("New Desk", "Neuer Tisch", "Mēnsa nova")
                } else {
                    self.t("Rename Desk", "Tisch umbenennen", "Nōmen mūtā")
                }
            }
            Edit::NotebookName(true) => {
                self.t("New notebook", "Neues Notizbuch", "Commentāriī novī")
            }
            Edit::NotebookName(false) => {
                self.t("Rename notebook", "Notizbuch umbenennen", "Nōmen mūtā")
            }
            Edit::ChapterName(true) => self.t("New chapter", "Neues Kapitel", "Caput novum"),
            Edit::ChapterName(false) => {
                self.t("Rename chapter", "Kapitel umbenennen", "Nōmen mūtā")
            }
            Edit::NotebookSearch(_) => unreachable!(),
            Edit::Note(id, span) => {
                let doc = &session.docs[id];
                existing = doc.note(span).is_some();
                let excerpt = doc
                    .slice(span)
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
                self.c.clip(Rect(x + 24., y + 48., w - 48., 30.));
                self.c.text(Italic, 18., x + 24., y + 70., &excerpt, FAINT);
                self.c.unclip();
                self.t("Personal annotation", "Anmerkung", "Adnotātiō")
            }
            Edit::Field(_) | Edit::Passage(..) | Edit::TopicSearch(_) | Edit::Search(_) => {
                unreachable!()
            }
            Edit::DeleteDesk => self.t("Delete Desk?", "Tisch löschen?", "Mēnsam dēlēre?"),
            Edit::Message => "LanguageOS",
            Edit::Background => {
                self.c.text(
                    UiFont,
                    14.,
                    x + 24.,
                    y + 67.,
                    self.t(
                        "Enter six hex digits, e.g. #EAE4D9",
                        "Sechs Hex-Ziffern, z. B. #EAE4D9",
                        "RGB · #EAE4D9",
                    ),
                    if editor.invalid { RED } else { FAINT },
                );
                self.t(
                    "Scholar background",
                    "Scholar-Hintergrund",
                    "Scholar · Color",
                )
            }
        };
        self.c.text(Bold, 17., x + 24., y + 33., title, INK);
        self.button(Cancel, x + w - 25., y + 26., CLOSE);
        if matches!(editor.purpose, Edit::Message) {
            wrapped(self.c, &editor.text, x + 24., y + 79., w - 48., 16., INK);
            return;
        }
        if matches!(editor.purpose, Edit::DeleteDesk) {
            self.c.clip(Rect(x + 24., y + 46., w - 48., 30.));
            self.c
                .text(Italic, 18., x + 24., y + 67., &session.name, INK);
            self.c.unclip();
            let message = self.t(
                "This removes the windows and sticky notes on this Desk. Books, annotations and notebooks stay.",
                "Fenster und Haftnotizen auf diesem Tisch werden gelöscht. Bücher, Anmerkungen und Notizbücher bleiben erhalten.",
                "Fenestrae et schedulae huius mēnsae dēlēbuntur. Librī, adnotātiōnēs et commentāriī manēbunt.",
            );
            wrapped(self.c, message, x + 24., y + 99., w - 48., 16., INK);
            self.dialog_buttons(
                x + w,
                y + 162.,
                ConfirmDelete,
                self.t("Delete", "Löschen", "Dēlē"),
            );
            return;
        }
        let field = Rect(x + 24., y + 88., w - 48., 46.);
        self.c.fill(field, 0., BLUE);
        self.c.fill(
            Rect(field.0 + 1., field.1 + 1., field.2 - 2., 44.),
            0.,
            0xffffff,
        );
        self.c
            .clip(Rect(field.0 + 10., field.1 + 3., field.2 - 20., 40.));
        let before = &editor.text[..editor.cursor];
        let mut display = editor.text.clone();
        display.insert_str(editor.cursor, &editor.preedit);
        let dx = self.c.width(UiFont, 17., before) + self.c.width(UiFont, 17., &editor.preedit);
        let left = field.0 + 11. - (dx - field.2 + 26.).max(0.);
        if editor.selected_all {
            self.c.fill(Rect(left, y + 99., dx, 24.), 0., SELECT);
        }
        self.c.text(UiFont, 17., left, y + 117., &display, INK);
        self.c.fill(Rect(left + dx, y + 101., 1., 21.), 0., BLUE);
        self.c.unclip();
        if existing {
            let rect = Rect(x + 16., y + 162., 173., 34.);
            let a = if editor.confirm {
                ConfirmDelete
            } else {
                Delete
            };
            let label = if editor.confirm {
                self.t("Confirm deletion", "Löschen bestätigen", "Dēlē")
            } else {
                self.t("Delete", "Löschen", "Dēlē")
            };
            if self.hit(rect, a) {
                self.c.fill(rect, 0., 0xf3e1d9)
            }
            self.c.text(UiFont, 14., x + 24., y + 184., label, 0x90382a);
        }
        self.dialog_buttons(x + w, y + 162., Save, self.t("Save", "Speichern", "Servā"));
    }

    fn dialog_buttons(&mut self, right: f32, y: f32, accept: Action, label: &str) {
        for (dx, action, name) in [
            (224., Cancel, self.t("Cancel", "Abbrechen", "Redī")),
            (117., accept, label),
        ] {
            let r = Rect(right - dx, y, 94., 34.);
            let over = self.hit(r, action);
            let (bg, fg) = match action {
                Cancel => (if over { LINE } else { 0xedeae0 }, INK),
                ConfirmDelete => (if over { INK } else { RED }, PAPER),
                _ => (if over { INK } else { BLUE }, PAPER),
            };
            self.c.fill(r, 0., bg);
            self.c.center(Bold, 14., r.0 + 47., y + 22., name, fg);
        }
    }
}

// A window can be resized on every pointer event. Only re-shape its words
// when the type size changes. The document is immutable for this view.
fn typeset(c: &mut Canvas, doc: &Document, layout: &mut Layout, width: f32, size: f32) {
    let text = doc.source.text();
    if layout.size != size {
        layout.size = size;
        layout.items.clear();
        let mut widths = std::collections::HashMap::new();
        for (start, chunk) in doc.tokens() {
            if chunk.chars().all(char::is_whitespace) {
                continue;
            }
            if let Some(table) = doc.table_at(start) {
                if start == table.span.start {
                    layout.items.push((table.span, Rect::default(), false));
                }
                continue;
            }
            let word = chunk.chars().any(char::is_alphanumeric);
            let span = Span {
                start,
                end: start + chunk.len(),
            };
            // Hidden markers keep their source position for margin numbers and jumps.
            let visible = doc.slice(span);
            let mut advance = 0.;
            LineStyle::reader(doc, start).runs(visible, |face, s| {
                advance += *widths
                    .entry((face, s))
                    .or_insert_with(|| c.width(face, size, s));
            });
            layout
                .items
                .push((span, Rect(0., 0., advance, size * 1.31), word));
        }
    }
    layout.width = width;
    let space = c.width(Roman, size, " ");
    let line = size * 1.42;
    let (mut x, mut y, mut prev) = (0., 10., 0);
    let mut breaks = doc
        .alignment()
        .filter(|_| layout.aligned)
        .into_iter()
        .flat_map(|m| &m.segments)
        .map(|s| s.start)
        .peekable();
    for (span, r, word) in &mut layout.items {
        let gap = &text[prev..span.start];
        if breaks.next_if_eq(&span.start).is_some() && x > 0. {
            x = 0.;
            y += line * 1.55;
        } else if gap == " " {
            x += space;
        } else if !gap.is_empty() {
            let mut chars = gap.chars().peekable();
            while let Some(ch) = chars.next() {
                match ch {
                    '\n' | '\r' => {
                        if ch == '\r' && chars.peek() == Some(&'\n') {
                            chars.next();
                        }
                        y += if x == 0. { line * 0.55 } else { line };
                        x = 0.;
                    }
                    '\t' => x += space * 4.,
                    _ => x += space,
                }
            }
        }
        if let Some(table) = doc.table_at(span.start) {
            let height = Grid::new(c, table, width, size).height.max(size + 23.);
            *r = Rect(0., y, width, height);
            prev = span.end;
            y += height - line;
            x = width;
            continue;
        }
        if x > 0. && x + r.2 > width && *word {
            x = 0.;
            y += line;
        }
        r.0 = x;
        r.1 = y;
        x += r.2;
        prev = span.end;
    }
    crate::multilingual::position(text, &mut layout.items, width);
    layout.height = y + line;
}
fn wrapped(c: &mut Canvas, text: &str, x: f32, y: f32, width: f32, size: f32, color: u32) -> f32 {
    wrap_words(
        c,
        text,
        Rect(x, y, width, size),
        color,
        LineStyle::default(),
        |_, _, _| false,
    )
}
#[derive(Clone, Copy, Default)]
struct LineStyle<'a> {
    bold: &'a [std::ops::Range<usize>],
    offset: usize,
}

impl<'a> LineStyle<'a> {
    fn reader(doc: &'a Document, pos: usize) -> Self {
        doc.styles().map_or_else(Self::default, |s| Self {
            bold: &s.bold,
            offset: s.offset(pos),
        })
    }

    fn width(self, c: &mut Canvas, text: &str, size: f32) -> f32 {
        let mut width = 0.;
        self.runs(text, |face, s| width += c.width(face, size, s));
        width
    }

    fn draw(self, c: &mut Canvas, text: &str, size: f32, mut x: f32, y: f32, color: u32) {
        self.runs(text, |face, s| {
            c.text(face, size, x, y, s, color);
            if s.len() != text.len() {
                x += c.width(face, size, s);
            }
        });
    }

    // Keep one hit target per word even when a punctuation mark or suffix
    // has a different weight from the rest of the word.
    fn runs<'t>(self, word: &'t str, mut emit: impl FnMut(crate::paint::Face, &'t str)) {
        let mut pos = self.offset;
        let end = pos + word.len();
        let first = self.bold.partition_point(|r| r.end <= pos);
        for r in &self.bold[first..] {
            if r.start >= end {
                break;
            }
            if pos < r.start {
                emit(Roman, &word[pos - self.offset..r.start - self.offset]);
                pos = r.start;
            }
            let next = r.end.min(end);
            emit(RomanBold, &word[pos - self.offset..next - self.offset]);
            pos = next;
        }
        if pos < end {
            emit(Roman, &word[pos - self.offset..]);
        }
    }
}
fn wrap_words(
    c: &mut Canvas,
    text: &str,
    Rect(x, mut y, width, size): Rect,
    color: u32,
    mut style: LineStyle,
    mut selected: impl FnMut(Rect, &str, bool) -> bool,
) -> f32 {
    let mut dx = 0.;
    let mut highlight = SelectionRun::default();
    for part in text.split_inclusive(char::is_whitespace) {
        let word = part.trim_end();
        let run = style;
        style.offset += part.len();
        if word.is_empty() {
            continue;
        }
        let advance = run.width(c, word, size);
        if dx > 0. && dx + advance > width {
            dx = 0.;
            y += size * 1.41
        }
        if advance > width {
            for (i, g) in word.grapheme_indices(true) {
                let face = if run.bold.iter().any(|r| r.contains(&(run.offset + i))) {
                    RomanBold
                } else {
                    Roman
                };
                let step = c.width(face, size, g);
                if dx > 0. && dx + step > width {
                    dx = 0.;
                    y += size * 1.41;
                }
                let r = Rect(x + dx, y - size, step, size * 1.3);
                if selected(r, g, i > 0) {
                    c.fill(highlight.join(r), 0., REFERENCE_SELECTION);
                }
                c.text(face, size, x + dx, y, g, color);
                dx += step;
            }
        } else {
            let r = Rect(x + dx, y - size, advance, size * 1.3);
            if selected(r, word, false) {
                c.fill(highlight.join(r), 0., REFERENCE_SELECTION);
            }
            run.draw(c, word, size, x + dx, y, color);
            dx += advance;
        }
        dx += size * 0.255
    }
    y + size * 1.41
}
pub fn draw(d: &mut Desk, c: &mut Canvas) {
    d.hits.clear();
    parallel::prepare(c, &mut d.session, d.focus);
    let [w, h] = d.size;
    let inline = d.editor.as_ref().filter(|e| e.search_window().is_some());
    let modal = d.editor.is_some() && inline.is_none();
    let pointer = if d.menu.is_none() && !modal && d.picker.is_none() {
        d.pointer
    } else {
        [-1.; 2]
    };
    let hot_slip = d
        .session
        .slips
        .iter()
        .rposition(|v| v.rect.contains(pointer) || v.clip_rect().contains(pointer));
    let hot = if hot_slip.is_none() {
        d.session
            .windows
            .iter()
            .rposition(|win| win.rect.contains(pointer))
    } else {
        None
    };
    let selected_reader = d.reader();
    let drop_target = d.drop_notebook();
    let slip_target = d.drop_slip();
    let dragging_table = d.dragging_table();
    let mut ui = Ui {
        account: &d.account,
        language_search: &d.language_search,
        reference_paint: Default::default(),
        inline,
        c,
        hits: &mut d.hits,
        id: None,
        mouse: d.pointer,
        lang: d.session.lang,
        skin: d.session.skin,
    };
    ui.skin.desk(ui.c, d.session.scholar_bg);
    let offsets = ui.bar(w, d.menu, &d.session.name);
    if !d.focus
        && let Some(index) = selected_reader
        && let Some(span) = d.session.windows[index].span
    {
        // Fit the visible label around a loose Slip. Copy always uses the full reference.
        let x = 0.;
        let y = h - 34.;
        let mut room = w * 0.52;
        for v in &d.session.slips {
            if v.rect.1 + v.rect.3 > y && v.rect.1 < h && v.rect.0 > x + 145. {
                room = room.min(v.rect.0 - x - 10.);
            }
        }
        let doc = &d.session.docs[d.session.windows[index].doc];
        // Only shape a bounded preview while dragging over long passages.
        let excerpt = doc
            .slice(span)
            .graphemes(true)
            .take(101)
            .collect::<String>();
        let words = excerpt.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut preview = format!("{}  ·  “{}”", doc.address(span), words);
        if !preview.starts_with(&format!("{} ", doc.title))
            && doc.title.len() < 256
            && ui
                .c
                .width(Roman, 13., &format!("{}  ·  {}", doc.title, preview))
                + 77.
                <= room
        {
            preview = format!("{}  ·  {}", doc.title, preview);
        }
        if ui.c.width(Roman, 13., &preview) + 77. > room || excerpt.len() < span.end - span.start {
            let mut used = ui.c.width(Roman, 13., "…") + 77.;
            let end = preview
                .grapheme_indices(true)
                .find(|(_, token)| {
                    used += ui.c.width(Roman, 13., token);
                    used > room
                })
                .map_or(preview.len(), |(idx, _)| idx);
            preview.truncate(end);
            preview.push('…');
        }
        let width = (ui.c.width(Roman, 13., &preview) + 77.).min(room);
        ui.citation(&preview, Rect(x, y, width, h - y));
    }
    let count = d.session.windows.len();
    for i in 0..count {
        let win = &d.session.windows[i];
        let active = i + 1 == count;
        if d.focus && !active {
            continue;
        }
        let r = if d.focus {
            Rect(12., 49., w - 24., h - 61.)
        } else {
            win.rect
        };
        ui.id = Some(i);
        ui.mouse = if !modal && d.menu.is_none() && (hot == Some(i) || d.focus) {
            d.pointer
        } else {
            [-1.; 2]
        };
        if win.kind == News {
            let win = &mut d.session.windows[i];
            let mark = (ui.hits.len(), ui.c.quads.len());
            win.limit = ui.news(&d.news, win, r, active, d.focus);
            if win.scroll > win.limit {
                win.scroll = win.limit;
                ui.hits.truncate(mark.0);
                ui.c.quads.truncate(mark.1);
                ui.news(&d.news, win, r, active, d.focus);
            }
            continue;
        }
        if win.kind == Notebook {
            let win = &mut d.session.windows[i];
            let mark = (ui.hits.len(), ui.c.quads.len(), win.scroll);
            ui.notebook(
                win,
                &d.session.notebooks,
                r,
                active && d.active_slip.is_none(),
                drop_target == Some(i),
                d.focus,
            );
            if win.scroll != mark.2 {
                ui.hits.truncate(mark.0);
                ui.c.quads.truncate(mark.1);
                ui.notebook(
                    win,
                    &d.session.notebooks,
                    r,
                    active && d.active_slip.is_none(),
                    drop_target == Some(i),
                    d.focus,
                );
            }
            continue;
        }
        if let Some(b) = &win.browser {
            let mark = (ui.hits.len(), ui.c.quads.len());
            let limit = ui.library(&d.session, b, r, active, d.focus);
            let win = &mut d.session.windows[i];
            win.limit = limit;
            let browser = win.browser.as_mut().unwrap();
            if browser.current.scroll > limit {
                browser.current.scroll = limit;
                ui.hits.truncate(mark.0);
                ui.c.quads.truncate(mark.1);
                ui.library(
                    &d.session,
                    d.session.windows[i].browser.as_ref().unwrap(),
                    r,
                    active,
                    d.focus,
                );
            }
            continue;
        }
        let win = &mut d.session.windows[i];
        let doc = if win.kind == Reader {
            d.session.docs.get(win.doc)
        } else {
            win.resource.and_then(|i| d.session.docs.get(i))
        };
        let show_language = win.resource.is_some()
            && doc.and_then(|d| d.source.package()).is_some_and(|p| {
                d.session
                    .docs
                    .iter()
                    .filter_map(|d| d.source.package())
                    .any(|other| {
                        other.meta.kind == p.meta.kind
                            && other.meta.subject() == p.meta.subject()
                            && other.meta.target_language() != p.meta.target_language()
                    })
            });
        win.resolve(&d.session.docs);
        let mark = (ui.hits.len(), ui.c.quads.len(), win.scroll);
        ui.panel(win, doc, show_language, r, active, d.focus);
        win.scroll = win.scroll.clamp(0., win.limit);
        if win.scroll != mark.2 {
            ui.hits.truncate(mark.0);
            ui.c.quads.truncate(mark.1);
            ui.panel(win, doc, show_language, r, active, d.focus)
        }
    }
    ui.id = None;
    if !d.focus {
        for (i, v) in d.session.slips.iter_mut().enumerate() {
            ui.mouse = if Some(i) == hot_slip {
                pointer
            } else {
                [-1.; 2]
            };
            ui.slip(
                i,
                v,
                d.active_slip == Some(i),
                slip_target == Some(i),
                d.confirm_slip == Some(i),
            );
        }
    }
    ui.mouse = d.pointer;
    if let Some(p) = &mut d.picker
        && let Some(win) = d.session.windows.last()
    {
        let r = if d.focus {
            Rect(12., 49., w - 24., h - 61.)
        } else {
            win.rect
        };
        ui.picker(p, win, &d.session.docs[win.doc], r, d.size);
    }
    if let Some(m) = d.menu {
        ui.hits.retain(|hit| {
            hit.window.is_none() && (matches!(hit.action,Menu(n) if n!=m) || hit.action == Library)
        });
        let mx = if m == 12 {
            w
        } else {
            offsets.get(m).copied().unwrap_or_else(|| {
                d.session.windows.last().map_or(12., |win| {
                    win.rect.0 + if m == 11 { win.rect.2 * 0.5 } else { 16. }
                })
            })
        };
        d.menu_limit = ui.menu(m, mx, &d.session, d.size, d.menu_offset);
        d.menu_offset = d.menu_offset.min(d.menu_limit);
    }
    if let Some(editor) = &d.editor
        && modal
    {
        ui.hits.clear();
        if let Some(form) = &d.form {
            ui.book_form(form, editor, d.size);
        } else if let Edit::Passage(id, n, stage) = editor.purpose {
            let r = if d.focus {
                Rect(12., 49., w - 24., h - 61.)
            } else {
                d.session.windows.last().unwrap().rect
            };
            ui.write_passage(editor, &d.session.docs[id], n, stage, r);
        } else {
            ui.editor(editor, &d.session, d.size);
        }
    }
    if dragging_table
        && drop_target.is_none()
        && let Some(note) = &mut d.clipping
    {
        let before = ui.hits.len();
        ui.mouse = [-1.; 2];
        ui.slip(d.session.slips.len(), note, false, false, false);
        ui.hits.truncate(before);
    } else if drop_target.is_some() || slip_target.is_some() {
        let title = if let Some(i) = drop_target {
            let view = d.session.windows[i].notebook.as_ref().unwrap();
            &d.session.notebooks[view.book].chapters[view.chapter].title
        } else {
            ui.t("Sticky note", "Haftnotiz", "Schedula")
        };
        let item = match d
            .clipping
            .as_ref()
            .and_then(|n| n.page.quotes.first())
            .and_then(|q| q.block.as_ref())
        {
            Some(block) if block.drawing.is_some() => ui.t("Diagram", "Diagramm", "Figūra"),
            Some(_) => ui.t("Table", "Tabelle", "Tabula"),
            None => ui.t("Quote", "Zitat", "Verba"),
        };
        let label = format!("{item}  ·  {title}");
        let width = (ui.c.width(UiFont, 13., &label) + 44.).min(w * 0.45);
        let left = (d.pointer[0] + 13.).min(w - width - 5.);
        let top = (d.pointer[1] + 14.).min(h - 34.);
        let r = Rect(left, top, width, 28.);
        ui.skin.popup(ui.c, r);
        ui.c.icon(LINK, left + 8., top + 6., 16., 1.5, BLUE);
        ui.c.clip(Rect(left + 28., top, width - 33., 28.));
        ui.c.text(UiFont, 13., left + 30., top + 19., &label, BLUE);
        ui.c.unclip();
    } else if let Some(marker) = d.marker.filter(|m| m.moved) {
        ui.marker_preview(marker, &d.session, d.size);
    } else if d.show_help {
        ui.help(&d.session, d.size);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_includes_only_spaces_between_words_on_the_same_line() {
        let mut run = SelectionRun::default();
        let first = run.join(Rect(22., 10., 36., 18.));
        let next = run.join(Rect(62., 10., 12., 18.));
        assert_eq!(first.0, 22.);
        assert_eq!(next.0, first.0 + first.2);
        assert_eq!(next.0 + next.2, 74.);
        let wrapped = run.join(Rect(90., 34., 20., 18.));
        assert_eq!(wrapped.0, 90.);
        assert_eq!(wrapped.2, 20.);
    }
}
