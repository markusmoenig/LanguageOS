// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::{
    author::{FIELDS, Form, TABS},
    packages::{Distribution, Resource, Stage},
};
impl Ui<'_> {
    pub(super) fn choice(&mut self, r: Rect, action: Action, label: &str, active: bool) {
        let over = self.hit(r, action);
        self.c.fill(
            r,
            0.,
            if active {
                if over { INK } else { BLUE }
            } else if over {
                SELECT
            } else {
                0xefeae1
            },
        );
        self.c.center(
            UiFont,
            13.,
            r.0 + r.2 / 2.,
            r.1 + r.3 / 2. + 4.,
            label,
            if active { PAPER } else { INK },
        );
    }
    pub(super) fn book_form(&mut self, f: &Form, e: &Editor, [width, height]: [f32; 2]) {
        let (w, h) = (660., 534.);
        let x = (width - w) / 2.;
        let y = (height - h) / 2.;
        self.skin.popup(self.c, Rect(x, y, w, h));
        let l = x + 23.;
        let m = &f.book.meta;
        let title = match (m.kind, f.editing) {
            (Resource::Dictionary, _) => "Dictionary",
            (Resource::Translation, None) => "Create translation",
            (Resource::Translation, Some(_)) => "Edit translation",
            (_, Some(_)) => "Edit book",
            _ => "New book",
        };
        self.c.text(Italic, 20., l, y + 32., title, INK);
        self.c
            .text(UiFont, 12., x + 408., y + 30., "Local draft", FAINT);
        self.button(Cancel, x + w - 24., y + 24., CLOSE);
        for (n, name) in TABS.iter().enumerate() {
            self.choice(
                Rect(l + n as f32 * 154., y + 49., 152., 30.),
                BookTab(n),
                name,
                f.tab == n,
            );
        }
        for (n, &(k, label)) in FIELDS[f.tab].iter().enumerate() {
            if k == crate::author::Field::Translator && m.kind != Resource::Translation {
                continue;
            }
            let label = if k == crate::author::Field::Output {
                match m.kind {
                    Resource::Translation => "Translation",
                    Resource::Dictionary => "Definitions in",
                    _ => "Explained in",
                }
            } else {
                label
            };
            let top = if f.tab == 3 {
                y + 197.
            } else {
                y + 96. + n as f32 * 43.
            };
            let r = Rect(l + 150., top, 462., 34.);
            let active = matches!(e.purpose,Edit::Field(field) if field==k);
            let hot = !f.locked(k) && self.hit(r, BookField(k));
            self.c.text(
                UiFont,
                13.,
                l,
                top + 22.,
                label,
                if active { BLUE } else { FAINT },
            );
            self.c.fill(
                r,
                0.,
                if active {
                    0xe9eff6
                } else if hot {
                    0xf8efd8
                } else {
                    0xf4f0ea
                },
            );
            self.c.clip(Rect(r.0 + 7., top, r.2 - 14., 34.));
            if active {
                let mut text = e.text.clone();
                text.insert_str(e.cursor, &e.preedit);
                let delta = self
                    .c
                    .width(UiFont, 15., &text[..e.cursor + e.preedit.len()]);
                let left = r.0 + 9. - (delta - r.2 + 23.).max(0.);
                if e.selected_all {
                    self.c.fill(Rect(left, top + 6., delta, 21.), 0., SELECT);
                }
                self.c.text(UiFont, 15., left, top + 22., &text, INK);
                self.c.fill(Rect(left + delta, top + 7., 1., 20.), 0., BLUE);
            } else {
                self.c.text(
                    UiFont,
                    15.,
                    r.0 + 9.,
                    top + 22.,
                    &if matches!(
                        k,
                        crate::author::Field::Language | crate::author::Field::Output
                    ) && !f.value(k).is_empty()
                    {
                        crate::languages::label(f.value(k), self.lang)
                    } else {
                        f.value(k).into()
                    },
                    if f.locked(k) { FAINT } else { INK },
                );
            }
            self.c.unclip();
        }
        match f.tab {
            0 => {
                if m.kind != Resource::Translation {
                    if f.editing.is_none() || m.kind != Resource::Dictionary {
                        self.choice(
                            Rect(l + 150., y + 225., 104., 33.),
                            BookType(Resource::Book),
                            "Text",
                            m.kind == Resource::Book,
                        );
                        self.choice(
                            Rect(l + 258., y + 225., 104., 33.),
                            BookType(Resource::Grammar),
                            "Grammar",
                            m.kind == Resource::Grammar,
                        );
                    }
                    if f.editing.is_none() && f.original.is_none() || m.kind == Resource::Dictionary
                    {
                        self.choice(
                            Rect(l + 366., y + 225., 110., 33.),
                            BookType(Resource::Dictionary),
                            "Dictionary",
                            m.kind == Resource::Dictionary,
                        );
                    }
                    if f.editing.is_none() {
                        self.choice(
                            Rect(l + 480., y + 225., 100., 33.),
                            BookType(Resource::Script),
                            "Script",
                            m.kind == Resource::Script,
                        );
                    }
                    self.c.text(UiFont, 13., l, y + 247., "Resource", FAINT);
                }
                if f.editing.is_none() || m.kind == Resource::Dictionary {
                    let label = if matches!(m.kind, Resource::Translation | Resource::Dictionary) {
                        "Import TSV…"
                    } else {
                        "Import text / TSV…"
                    };
                    self.choice(Rect(l, y + 394., 150., 31.), ImportRows, label, false);
                }
                self.c
                    .text(UiFont, 13., l + 166., y + 415., &f.book.progress(), FAINT);
                let hint = if m.kind == Resource::Dictionary {
                    "Import a TSV with a headword and a definition per line. This replaces the entry list."
                } else if m.kind == Resource::Translation {
                    "Save to write beside the source. Click a reference to edit its passage."
                } else {
                    "Save to write paragraph by paragraph. Blank lines separate imported paragraphs."
                };
                if f.error.is_empty() {
                    self.c.text(UiFont, 13., l, y + 449., hint, FAINT);
                }
            }
            1 => {
                self.c.clip(Rect(l, y + 396., w - 46., 41.));
                self.c.text(
                    UiFont,
                    12.,
                    l,
                    y + 413.,
                    &format!("Edition ID    {}", m.id),
                    FAINT,
                );
                if let Some(source) = &m.translated_from {
                    self.c.text(
                        UiFont,
                        12.,
                        l,
                        y + 432.,
                        &format!("Translated from    {source}"),
                        FAINT,
                    );
                }
                self.c.unclip();
            }
            2 => {
                self.c.text(UiFont, 13., l, y + 338., "Distribution", FAINT);
                for (i, (d, name)) in [
                    (Distribution::Private, "Private"),
                    (Distribution::Community, "Community"),
                    (Distribution::Commercial, "Commercial"),
                ]
                .into_iter()
                .enumerate()
                {
                    self.choice(
                        Rect(l + 150. + i as f32 * 154., y + 316., 152., 32.),
                        Channel(d),
                        name,
                        m.distribution == d,
                    );
                }
                wrapped(
                    self.c,
                    "These settings describe an intended release. Your draft stays on this device. Export creates a readable folder, with no payment or access controls.",
                    l,
                    y + 382.,
                    608.,
                    15.,
                    FAINT,
                );
            }
            _ => {
                self.c.clip(Rect(l, y + 93., w - 46., 334.));
                self.c.text(Roman, 19., l, y + 121., &m.title, INK);
                self.c.text(
                    UiFont,
                    14.,
                    l,
                    y + 153.,
                    &format!(
                        "{}  ·  {}  ·  {:?}  ·  v{}",
                        m.direction(),
                        m.author,
                        m.distribution,
                        m.version
                    ),
                    FAINT,
                );
                self.c
                    .text(UiFont, 14., l, y + 183., &f.book.progress(), BLUE);
                self.c.unclip();
                if m.kind != Resource::Dictionary
                    && f.book
                        .rows
                        .iter()
                        .any(|p| p.stage != Stage::Finished && !p.text.trim().is_empty())
                {
                    self.choice(
                        Rect(l + 362., y + 160., 248., 30.),
                        FinishWritten,
                        "Mark written passages finished",
                        false,
                    );
                }
                wrapped(
                    self.c,
                    "Export includes drafts. Only finished Community editions can be submitted for review. Personal notes stay here. Evidence is private.",
                    l,
                    y + 267.,
                    600.,
                    15.,
                    INK,
                );
                self.choice(
                    Rect(l, y + 315., 31., 31.),
                    ConfirmRights,
                    if f.confirmed { "✓" } else { "" },
                    f.confirmed,
                );
                self.c.text(
                    UiFont,
                    14.,
                    l + 44.,
                    y + 336.,
                    "I have the rights to distribute this edition under the stated terms.",
                    INK,
                );
                self.choice(
                    Rect(l, y + 353., 31., 31.),
                    ConfirmHuman,
                    if f.human { "✓" } else { "" },
                    f.human,
                );
                self.c.text(
                    UiFont,
                    14.,
                    l + 44.,
                    y + 374.,
                    "I checked the edition and it contains no AI-generated material.",
                    INK,
                );
                let (caption, action) = if self.account.name.is_some() {
                    ("Submit for review", Submit)
                } else if let Some(code) = &self.account.code {
                    self.c.text(
                        UiFont,
                        14.,
                        l + 230.,
                        y + 423.,
                        &format!("Enter {code} on languageos.org"),
                        BLUE,
                    );
                    ("", Login(false))
                } else {
                    ("Sign in to submit…", Login(false))
                };
                if !caption.is_empty() {
                    self.choice(Rect(l + 216., y + 402., 210., 32.), action, caption, true);
                }
                self.choice(
                    Rect(l, y + 402., 195., 32.),
                    Export,
                    "Export package…",
                    true,
                );
            }
        }
        self.c.clip(Rect(l, y + 438., w - 46., 36.));
        self.c.text(
            UiFont,
            13.,
            l,
            y + 460.,
            &f.error,
            if f.error.starts_with("Submitted") || f.error.starts_with("Submitting") {
                BLUE
            } else {
                RED
            },
        );
        self.c.unclip();
        self.c.fill(Rect(l, y + 474., 612., 1.), 0., LINE);
        self.choice(Rect(l + 378., y + 488., 98., 32.), Cancel, "Cancel", false);
        self.choice(
            Rect(l + 484., y + 488., 128., 32.),
            Save,
            "Save draft",
            true,
        );
        if let Edit::Field(k @ (crate::author::Field::Language | crate::author::Field::Output)) =
            e.purpose
            && !e.text.is_empty()
            && crate::languages::resolve(&e.text).is_none()
        {
            let options = crate::languages::suggestions(&e.text);
            let top = if k == crate::author::Field::Language {
                y + 174.
            } else {
                y + 353. - 30. * options.len() as f32
            };
            for (n, id) in options.iter().enumerate() {
                let row = Rect(l + 150., top + n as f32 * 30., 462., 30.);
                let hot = self.hit(row, PickLanguage(k, id));
                self.c.fill(row, 0., if hot { SELECT } else { PAPER });
                self.c.text(
                    UiFont,
                    14.,
                    row.0 + 10.,
                    row.1 + 20.,
                    &crate::languages::label(id, self.lang),
                    INK,
                );
            }
        }
    }

    pub(super) fn write_passage(
        &mut self,
        e: &Editor,
        doc: &Document,
        n: usize,
        stage: Stage,
        r: Rect,
    ) {
        let draft = doc.source.draft().unwrap();
        let width = r.2 - 16.;
        let height = (r.3 - 52.).min(358.);
        let x = r.0 + 8.;
        let y = r.1 + 43.;
        self.skin.popup(self.c, Rect(x, y, width, height));
        let l = x + 15.;
        let label = draft
            .rows
            .get(n)
            .and_then(|p| p.address.clone())
            .unwrap_or_else(|| format!("¶{}", n + 1));
        self.c.text(Italic, 16., l, y + 26., &label, RED);
        self.c
            .text(UiFont, 12., l + 70., y + 25., &draft.progress(), FAINT);
        self.button(Cancel, x + width - 20., y + 19., CLOSE);
        let field = Rect(l, y + 42., width - 30., height - 149.);
        self.c.fill(field, 0., 0xf6f1e8);
        self.c.clip(field);
        let mut text = e.text.clone();
        text.insert_str(e.cursor, &e.preedit);
        let mut caret = (0., 0.);
        let mut pos = (0., 0.);
        let mut lines = vec![];
        let mut line = String::new();
        let cursor = e.cursor + e.preedit.len();
        let measure = field.2 - 22.;
        for (offset, chunk) in crate::multilingual::words(&text) {
            if pos.0 > 0.
                && !chunk.trim().is_empty()
                && pos.0 + self.c.width(Roman, 17., chunk) > measure
            {
                lines.push(std::mem::take(&mut line));
                pos = (0., pos.1 + 24.);
            }
            for (i, g) in chunk.grapheme_indices(true) {
                let dx = self.c.width(Roman, 17., g);
                if pos.0 + dx > measure {
                    lines.push(std::mem::take(&mut line));
                    pos = (0., pos.1 + 24.);
                }
                if offset + i == cursor {
                    caret = pos;
                }
                line.push_str(g);
                pos.0 += dx;
            }
        }
        if cursor == text.len() {
            caret = pos;
        }
        lines.push(line);
        let top = field.1 + 22. - (caret.1 + 32. - field.3).max(0.);
        for (i, line) in lines.iter().enumerate() {
            let baseline = top + i as f32 * 24.;
            if baseline >= field.1 && baseline < field.1 + field.3 + 17. {
                if e.selected_all {
                    let w = self.c.width(Roman, 17., line);
                    self.c
                        .fill(Rect(l + 9., baseline - 17., w, 22.), 0., SELECT);
                }
                self.c.text(Roman, 17., l + 9., baseline, line, INK);
            }
        }
        self.c.fill(
            Rect(l + 9. + caret.0, top + caret.1 - 15., 1., 20.),
            0.,
            BLUE,
        );
        self.c.unclip();
        let bottom = y + height;
        if e.invalid {
            self.c.text(
                UiFont,
                12.,
                l,
                bottom - 87.,
                "Move or remove this passage’s annotation first.",
                RED,
            );
        }
        for (i, (tag, label)) in [
            (Stage::Draft, "Draft"),
            (Stage::Reviewed, "Reviewed"),
            (Stage::Finished, "Finished"),
        ]
        .into_iter()
        .enumerate()
        {
            self.choice(
                Rect(l + i as f32 * 100., bottom - 79., 98., 28.),
                Review(tag),
                label,
                tag == stage,
            );
        }
        self.choice(Rect(l, bottom - 41., 76., 28.), Cancel, "Cancel", false);
        self.choice(
            Rect(x + width - 210., bottom - 41., 72., 28.),
            Save,
            "Save",
            false,
        );
        if n + 1 < draft.rows.len()
            || (draft.meta.kind != Resource::Translation && doc.source.volume().is_none())
        {
            self.choice(
                Rect(x + width - 132., bottom - 41., 117., 28.),
                SaveNext,
                "Save & next",
                true,
            );
        }
    }
}
