// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::{
    author::FIELDS,
    packages::{Manuscript, Passage},
};
impl Desk {
    pub(super) fn sync_readers(&mut self, i: usize, pos: usize) {
        let windows = &mut self.session.windows;
        if !windows[i].linked {
            return;
        }
        windows[i].unmatched = false;
        let source = &self.session.docs[windows[i].doc];
        let force = windows[i].jump.is_some() && windows[i].layout.peer.is_some();
        let keys = source.linked_anchors(pos);
        let mut group_start = None;
        for w in windows.iter_mut().filter(|w| w.kind == Reader && w.linked) {
            let other = &self.session.docs[w.doc];
            if !source.related(other) {
                continue;
            }
            let target = source.linked_position(&keys, other);
            w.unmatched = target.is_none();
            if let Some(start) = target {
                // Both Latin links in a shared range must land at its first line.
                if force
                    && let Some(segment) = other.alignment().and_then(|map| map.at(start))
                    && segment.anchors.len() > 1
                {
                    group_start = other.linked_position(&segment.anchors, source);
                }
                // Preserve manual scrolling inside a shared or merged passage.
                let aligned = w.jump.or(w.top).is_some_and(|current| {
                    other
                        .linked_anchors(current)
                        .iter()
                        .any(|k| keys.contains(k))
                });
                if force || !aligned {
                    w.jump = Some(start);
                }
                w.reveal = false;
            }
        }
        if group_start.is_some() {
            windows[i].jump = group_start;
        }
    }
    pub(super) fn parallel(&mut self, id: usize, target: usize) {
        let a = &self.session.docs[id];
        let b = &self.session.docs[target];
        if !a.related(b) {
            return;
        }
        let linked = a.scheme() == b.scheme();
        let chapter = self
            .browser()
            .filter(|b| b.current.doc == Some(id))
            .and_then(|b| b.current.chapter.take());
        let pos = self.session.position(id);
        if let Some(i) = self
            .session
            .windows
            .iter()
            .rposition(|w| w.kind == Reader && w.doc == id)
        {
            self.raise(i);
        } else {
            self.open(Reader, id, None);
            self.session.windows.last_mut().unwrap().jump = Some(pos);
        }
        if let Some(n) = chapter {
            self.jump_to(n);
        }
        let pos = self.session.position(id);
        self.open(Reader, target, None);
        let s = &mut self.session;
        let i = s.windows.len() - 2;
        let [width, height] = self.size;
        let width = (width - 48.) * 0.5;
        for (j, w) in s.windows[i..].iter_mut().enumerate() {
            w.rect = Rect(16. + j as f32 * (width + 16.), 54., width, height - 105.);
            w.linked = linked;
            w.unmatched = false;
        }
        self.sync_readers(i, pos);
    }
    pub(super) fn author(&mut self, id: Option<usize>, translate: bool) {
        let mut form = if let Some(id) = id {
            let doc = &self.session.docs[id];
            if let Some(draft) = doc.source.draft().filter(|_| !translate) {
                let mut form = Form::new(draft.clone());
                form.editing = Some(id);
                form
            } else {
                let mut form = Form::new(Manuscript::from_doc(doc, translate));
                form.original = Some(id);
                form
            }
        } else {
            Form::new(Manuscript::new_book())
        };
        let field = if translate {
            Field::Output
        } else {
            Field::Title
        };
        self.editor = Some(Editor::new(Edit::Field(field), form.value(field).into()));
        form.tab = 0;
        self.form = Some(form);
    }
    fn flush_field(&mut self) {
        if let Some(form) = &mut self.form
            && let Some(Editor {
                purpose: Edit::Field(f),
                text,
                ..
            }) = &self.editor
        {
            form.set(*f, text);
        }
    }
    pub fn next_field(&mut self, reverse: bool) {
        let Some(form) = &self.form else { return };
        let fields: Vec<_> = FIELDS[form.tab]
            .iter()
            .map(|v| v.0)
            .filter(|f| !form.locked(*f))
            .collect();
        if fields.is_empty() {
            return;
        }
        let current = fields
            .iter()
            .position(
                |f| matches!(self.editor.as_ref().map(|e|e.purpose),Some(Edit::Field(a)) if *f==a),
            )
            .unwrap_or(0);
        let n = if reverse {
            current + fields.len() - 1
        } else {
            current + 1
        };
        self.form_click(Action::BookField(fields[n % fields.len()]));
    }
    pub(super) fn form_click(&mut self, a: Action) -> Option<Action> {
        use Action::*;
        self.flush_field();
        let f = self.form.as_mut()?;
        f.error.clear();
        match a {
            PickLanguage(k, id) => {
                f.set(k, id);
                self.editor = Some(Editor::new(Edit::Message, String::new()));
            }
            BookField(k) if !f.locked(k) => {
                let mut editor = Editor::new(Edit::Field(k), f.value(k).into());
                editor.selected_all =
                    matches!(k, Field::Language | Field::Output) && !editor.text.is_empty();
                self.editor = Some(editor)
            }
            BookTab(t) => {
                f.tab = t;
                let field = FIELDS[t]
                    .iter()
                    .find(|(k, _)| !f.locked(*k))
                    .map(|(k, _)| *k);
                self.editor = Some(if let Some(k) = field {
                    Editor::new(Edit::Field(k), f.value(k).into())
                } else {
                    Editor::new(Edit::Message, String::new())
                });
            }
            BookType(kind) => {
                let dict = kind == Resource::Dictionary;
                if dict != (f.book.meta.kind == Resource::Dictionary)
                    && f.book.rows.iter().any(|r| !r.text.is_empty())
                {
                    f.error = "Choose the resource type before importing its text.".into();
                    return None;
                }
                f.book.meta.kind = kind;
                f.book.meta.format = if dict {
                    crate::packages::Format::Entries
                } else {
                    crate::packages::Format::Passages
                };
                f.confirmed = false;
            }
            Channel(ch) => {
                f.book.meta.distribution = ch;
                f.confirmed = false;
            }
            FinishWritten => {
                for row in &mut f.book.rows {
                    if !row.text.trim().is_empty() {
                        row.stage = Stage::Finished;
                    }
                }
                f.confirmed = false;
                f.human = false;
            }
            ConfirmHuman => f.human = !f.human,
            Login(_) | Submit => self.account_action(a),
            ConfirmRights => f.confirmed = !f.confirmed,
            ImportRows => return Some(ImportRows),
            Export => {
                if let Err(e) = f.book.check_export() {
                    f.error = e.to_string()
                } else if !f.confirmed {
                    f.error = "Confirm distribution rights first.".into()
                } else {
                    return Some(Export);
                }
            }
            Save => self.save_book(),
            Cancel => self.escape(),
            _ => {}
        }
        None
    }
    pub fn import_rows(&mut self, path: &std::path::Path) {
        let Some(f) = &mut self.form else { return };
        let result = std::fs::read_to_string(path)
            .map_err(anyhow::Error::from)
            .and_then(|data| {
                f.book.import(
                    data,
                    path.extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case("tsv")),
                )
            });
        if let Err(e) = result {
            f.error = e.to_string();
        }
        f.confirmed = false;
        f.human = false;
    }
    pub fn export_book(&mut self, path: &std::path::Path) {
        let Some(f) = &mut self.form else { return };
        if !f.confirmed {
            return;
        }
        match f.book.export(path) {
            Ok(folder) => {
                self.save_book();
                self.message(format!("Saved {} locally.", folder.display()));
            }
            Err(e) => f.error = e.to_string(),
        }
    }
    pub(super) fn save_book(&mut self) {
        self.flush_field();
        let mut form = self.form.take().unwrap();
        let data = match form.book.render(true) {
            Ok(p) => p,
            Err(e) => {
                form.error = e.to_string();
                self.form = Some(form);
                return;
            }
        };
        self.editor = None;
        self.hits.clear();
        let title = data.meta.title.clone();
        let translate = data.meta.kind == Resource::Translation;
        let dictionary = data.meta.kind == Resource::Dictionary;
        let source = Source::Draft {
            manuscript: Box::new(form.book),
            data: Some(Box::new(data)),
        };
        if let Some(i) = form.editing {
            let doc = &mut self.session.docs[i];
            doc.title = title;
            doc.source = source;
            if dictionary {
                doc.index();
                for w in self
                    .session
                    .windows
                    .iter_mut()
                    .chain(
                        self.session
                            .parked
                            .iter_mut()
                            .flat_map(|p| p.windows.iter_mut()),
                    )
                    .filter(|w| w.resource == Some(i))
                {
                    w.results = None;
                    w.scroll = 0.;
                }
            }
            return;
        }
        let id = self.session.docs.len();
        self.session.docs.push(Document::from_source(title, source));
        if dictionary {
            self.open(Dictionary, id, None);
            self.session.windows.last_mut().unwrap().resource = Some(id);
        } else if translate && let Some(origin) = form.original {
            self.parallel(origin, id);
        } else {
            self.open(Reader, id, None);
        }
    }
    pub(super) fn edit_passage(&mut self, n: usize) {
        let w = self.session.windows.last_mut().unwrap();
        let doc = &self.session.docs[w.doc];
        let Some(draft) = doc.source.draft() else {
            return;
        };
        let mut stage = Stage::Draft;
        let mut text = String::new();
        if let Some(row) = draft.rows.get(n) {
            text = row.text.clone();
            stage = row.stage;
            w.jump = Some(doc.paragraphs[n]);
        } else if n != draft.rows.len()
            || draft.meta.kind == Resource::Translation
            || doc.source.volume().is_some()
        {
            return;
        }
        self.editor = Some(Editor::new(Edit::Passage(w.doc, n, stage), text));
        if let Some(&pos) = doc.paragraphs.get(n) {
            self.sync_readers(self.session.windows.len() - 1, pos);
        }
    }
    pub(super) fn save_passage(&mut self, id: usize, n: usize, stage: Stage, mut editor: Editor) {
        let doc = &mut self.session.docs[id];
        let mut m = doc.source.draft().unwrap().clone();
        let text = editor.text.trim();
        let append = n == m.rows.len();
        if append && text.is_empty() {
            return;
        }
        if append {
            m.rows.push(Passage::empty(n))
        }
        let row = &mut m.rows[n];
        let start = doc
            .paragraphs
            .get(n)
            .copied()
            .unwrap_or(doc.source.text().len());
        let end = doc
            .paragraphs
            .get(n + 1)
            .copied()
            .unwrap_or(doc.source.text().len());
        if row.text != text
            && doc
                .notes
                .iter()
                .any(|a| a.span.start < end && a.span.end > start)
        {
            editor.invalid = true;
            self.editor = Some(editor);
            return;
        }
        row.text = text.into();
        row.stage = if text.is_empty() { Stage::Draft } else { stage };
        let Ok(data) = m.render(true) else {
            editor.invalid = true;
            self.editor = Some(editor);
            return;
        };
        let delta = data.text.len() as isize - doc.source.text().len() as isize;
        let shift = |x: usize| {
            if x >= end {
                x.saturating_add_signed(delta)
            } else if x >= start {
                start
            } else {
                x
            }
        };
        for a in &mut doc.notes {
            if a.span.start >= end {
                a.span.start = shift(a.span.start);
                a.span.end = shift(a.span.end);
            }
        }
        for positions in std::iter::once(&mut self.session.positions)
            .chain(self.session.parked.iter_mut().map(|p| &mut p.positions))
        {
            if let Some(pos) = positions.get_mut(&id) {
                *pos = shift(*pos);
            }
        }
        doc.source = Source::Draft {
            manuscript: Box::new(m),
            data: Some(Box::new(data)),
        };
        doc.index();
        for w in self
            .session
            .windows
            .iter_mut()
            .chain(
                self.session
                    .parked
                    .iter_mut()
                    .flat_map(|p| p.windows.iter_mut()),
            )
            .filter(|w| w.kind == Reader && w.doc == id)
        {
            w.layout = Layout::default();
            w.jump = w.jump.or(w.top).map(shift);
            w.top = w.top.map(shift);
            w.span = None;
        }
        self.session.windows.last_mut().unwrap().jump = Some(doc.paragraphs[n]);
    }
}
