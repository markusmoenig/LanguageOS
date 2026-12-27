// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::library::Page;

type Buttons = [(Action, String); 2];

fn size(bytes: u64) -> String {
    if bytes < 1024 * 1024 {
        format!("{} KB", bytes.div_ceil(1024))
    } else {
        format!("{:.1} MB", bytes as f64 / 1048576.)
    }
}

impl Ui<'_> {
    // A compact continuation of the work, with its own edition-specific action.
    pub(super) fn translation_link(
        &mut self,
        area: Rect,
        y: f32,
        m: &crate::packages::Metadata,
        action: Action,
        status: &str,
    ) -> f32 {
        let Rect(x, top, width, height) = area;
        let row = Rect(x + 10., y, width - 10., 27.);
        if y + row.3 > top && y < top + height {
            if self.clipped_hit(row, area, action) {
                self.c.fill(row, 0., SELECT);
            }
            self.c.fill(Rect(x + 13., y + 2., 1., 12.), 0., LINE);
            self.c.fill(Rect(x + 13., y + 13., 10., 1.), 0., LINE);
            let sw = self.c.width(UiFont, 12., status);
            self.c
                .text(UiFont, 12., x + width - sw - 4., y + 18., status, FAINT);
            let available = (width - sw - 42.).max(1.);
            let mut label = format!(
                "{}  ·  {}  ·  {}",
                self.kind_name(m.kind),
                self.direction(m),
                m.title
            );
            if let Some(name) = &m.translator {
                let full = format!("{label}  ·  {name}");
                if self.c.width(UiFont, 13., &full) <= available {
                    label = full;
                }
            }
            self.c.clip(Rect(x + 28., top, available, height));
            self.c.text(UiFont, 13., x + 29., y + 18., &label, BLUE);
            self.c.clip(area);
        }
        y + 28.
    }

    pub(super) fn release_status(&self, s: &Session, i: usize) -> (String, u32) {
        let store = s.store.as_ref().unwrap();
        let r = &store.index.resources[i];
        if store.updates(i) {
            (self.t("Update", "Update", "Renovā").to_owned(), RED)
        } else if s.installed_doc(&r.meta.id).is_some() {
            (
                self.t("Installed", "Installiert", "Īnstallātum").to_owned(),
                BLUE,
            )
        } else {
            (size(r.bytes), FAINT)
        }
    }
    pub(super) fn kind_name(&self, kind: Resource) -> &'static str {
        match kind {
            Resource::Book => self.t("Book", "Buch", "Liber"),
            Resource::Translation => self.t("Translation", "Übersetzung", "Versiō"),
            Resource::Dictionary => self.name(Dictionary),
            Resource::Grammar => self.name(Grammar),
            Resource::Script => self.t("Script", "Schrift", "Litterae"),
        }
    }
    pub(super) fn tab_name(&self, tab: Destination) -> &'static str {
        match tab {
            Destination::Mine => self.t("Local", "Lokal", "Locālia"),
            Destination::Discover => self.t("Library", "Bibliothek", "Bibliothēca"),
            Destination::Updates => self.t("Updates", "Updates", "Nova"),
        }
    }
    pub(super) fn category_name(&self, c: Resource) -> &'static str {
        match c {
            Resource::Book | Resource::Translation => self.t("Books", "Bücher", "Librī"),
            Resource::Dictionary => self.t("Dictionaries", "Wörterbücher", "Lexica"),
            Resource::Grammar => self.t("Grammars", "Grammatiken", "Grammaticae"),
            Resource::Script => self.t("Scripts", "Schriften", "Litterae"),
        }
    }
    pub(super) fn sections(&mut self, s: &Session, page: &Page, r: Rect) {
        let scripts = page.section() == Resource::Script
            || s.docs.iter().any(|d| {
                d.source
                    .package()
                    .is_some_and(|p| p.meta.kind == Resource::Script)
            })
            || s.store.as_ref().is_some_and(|store| {
                store
                    .index
                    .resources
                    .iter()
                    .any(|r| r.meta.kind == Resource::Script)
            });
        let kinds = [
            Resource::Book,
            Resource::Dictionary,
            Resource::Grammar,
            Resource::Script,
        ];
        let kinds = &kinds[..if scripts { 4 } else { 3 }];
        let size = if scripts && r.2 < 350. { 12. } else { 13. };
        let natural = |ui: &mut Self, kind| ui.c.width(UiFont, size, ui.category_name(kind));
        let space =
            (r.2 - kinds.iter().map(|&k| natural(self, k)).sum::<f32>()) / kinds.len() as f32;
        let mut x = r.0;
        for &kind in kinds {
            let width = natural(self, kind) + space;
            let tab = Rect(x, r.1, width, r.3);
            let over = self.hit(tab, Category(kind));
            let active = kind == page.section();
            if active || over {
                self.c.fill(tab, 0., if active { SELECT } else { 0xf4ecdc });
            }
            self.c.center(
                UiFont,
                size,
                x + width / 2.,
                r.1 + 18.,
                self.category_name(kind),
                if active { INK } else { BLUE },
            );
            x += width;
        }
    }
    pub(super) fn recommendations(
        &mut self,
        s: &Session,
        m: &crate::packages::Metadata,
        page: &Page,
        area: Rect,
        mut y: f32,
    ) -> f32 {
        let Some(store) = &s.store else { return y };
        let mut heading = false;
        for (i, r) in store.index.resources.iter().enumerate() {
            if !matches!(
                r.meta.kind,
                Resource::Dictionary | Resource::Grammar | Resource::Script
            ) || !r.meta.subject().eq_ignore_ascii_case(m.subject())
                || !page.accepts_target(&r.meta)
            {
                continue;
            }
            if !heading {
                self.c.text(
                    UiFont,
                    12.,
                    area.0,
                    y + 13.,
                    self.t(
                        "Recommended references",
                        "Empfohlene Nachschlagewerke",
                        "Instrumenta",
                    ),
                    FAINT,
                );
                heading = true;
                y += 19.;
            }
            let doc = s.installed_doc(&r.meta.id);
            let action = doc.map(Shelf).unwrap_or(Listing(i));
            let rect = Rect(area.0, y, area.2, 25.);
            if self.clipped_hit(rect, area, action) {
                self.c.fill(rect, 0., SELECT)
            }
            let status = self.release_status(s, i).0;
            let sw = self.c.width(UiFont, 12., &status);
            self.c.text(
                UiFont,
                12.,
                area.0 + area.2 - sw - 4.,
                y + 17.,
                &status,
                FAINT,
            );
            self.c.clip(Rect(area.0, area.1, area.2 - sw - 14., area.3));
            self.c.text(
                UiFont,
                13.,
                area.0 + 3.,
                y + 17.,
                &format!(
                    "{}  ·  {}  ·  {}",
                    self.kind_name(r.meta.kind),
                    self.language_name(r.meta.target_language().unwrap_or(r.meta.subject())),
                    r.meta.title
                ),
                BLUE,
            );
            self.c.clip(area);
            y += 25.;
        }
        if heading { y + 8. } else { y }
    }
    pub(super) fn library_tabs(&mut self, s: &Session, current: Destination, r: Rect) {
        let width = r.2 / 3.;
        let n = s.store.as_ref().map_or(0, |store| {
            (0..store.index.resources.len())
                .filter(|&i| store.updates(i))
                .count()
        });
        for (i, tab) in [
            Destination::Discover,
            Destination::Mine,
            Destination::Updates,
        ]
        .into_iter()
        .enumerate()
        {
            let mut label = self.tab_name(tab).to_string();
            if tab == Destination::Updates && n > 0 {
                label.push_str(&format!(" ({n})"))
            }
            let target = Rect(r.0 + width * i as f32, r.1, width, r.3);
            let over = self.hit(target, BrowseTab(tab));
            if over {
                self.c.fill(target, 0., 0xf4ecdc)
            }
            self.c.center(
                UiFont,
                13.,
                target.0 + width / 2.,
                r.1 + 20.,
                &label,
                if tab == current { RED } else { FAINT },
            );
            self.c.fill(
                Rect(
                    target.0,
                    r.1 + r.3 - 2.,
                    width,
                    if current == tab { 2. } else { 1. },
                ),
                0.,
                if current == tab { RED } else { LINE },
            );
        }
    }
    pub(super) fn discover(
        &mut self,
        s: &Session,
        page: &Page,
        area: Rect,
        mut y: f32,
    ) -> (f32, Buttons) {
        let x = area.0;
        let width = area.2;
        let mut actions = [
            (
                BrowseTab(Destination::Mine),
                self.tab_name(Destination::Mine).to_owned(),
            ),
            (
                Refresh,
                self.t("Refresh", "Aktualisieren", "Renovā").to_owned(),
            ),
        ];
        if s.busy {
            actions[1] = (Raise, self.t("Working…", "In Arbeit…", "Exspectā…").into())
        }
        let Some(store) = &s.store else {
            return (
                wrapped(
                    self.c,
                    self.t(
                        "No catalog configured.",
                        "Kein Katalog verfügbar.",
                        "Index deest.",
                    ),
                    x,
                    y + 24.,
                    width,
                    15.,
                    FAINT,
                ),
                actions,
            );
        };
        let entries = &store.index.resources;
        if let Some(id) = &page.listing
            && let Some((i, r)) = entries.iter().enumerate().find(|(_, r)| r.meta.id == *id)
        {
            let m = &r.meta;
            let doc = s.installed_doc(id);
            let update = store.updates(i);
            let mut details = format!(
                "{}   ·   {}   ·   v{}   ·   {}",
                self.kind_name(m.kind),
                self.direction(m),
                m.version,
                size(r.bytes)
            );
            if update && let Some(old) = store.active(id) {
                details = format!(
                    "{}   ·   {} → {}   ·   {}",
                    self.direction(m),
                    old.meta.version,
                    m.version,
                    size(r.bytes)
                );
            }
            y = wrapped(self.c, &m.title, x, y + 29., width, 21., INK);
            y = wrapped(self.c, &details, x, y, width, 14., BLUE);
            for info in std::iter::once(&m.author)
                .chain(m.translator.iter())
                .chain(m.edition.iter())
                .chain(m.description.iter())
            {
                y = wrapped(self.c, info, x, y, width, 14., FAINT);
            }
            if page.destination == Destination::Discover {
                for (other, edition) in entries
                    .iter()
                    .enumerate()
                    .filter(|(j, e)| *j != i && e.meta.work == m.work)
                {
                    if edition.meta.kind == Resource::Translation {
                        if !page.accepts_target(&edition.meta) {
                            continue;
                        }
                        let status = self.release_status(s, other).0;
                        y = self.translation_link(
                            area,
                            y - 10.,
                            &edition.meta,
                            Listing(other),
                            &status,
                        ) + 10.;
                    } else {
                        let link = Rect(x, y - 10., width, 29.);
                        if self.clipped_hit(link, area, Listing(other)) {
                            self.c.fill(link, 0., SELECT)
                        }
                        self.c.icon(LINK, x, link.1 + 7., 15., 1.6, BLUE);
                        let name = format!("{}  ·  {}", edition.meta.language, edition.meta.title);
                        self.c.text(UiFont, 13., x + 22., link.1 + 19., &name, BLUE);
                        y += 31.;
                    }
                }
            }
            if page.destination == Destination::Discover && m.kind == Resource::Book {
                y = self.recommendations(s, m, page, area, y - 4.) + 4.;
            }
            self.c.fill(Rect(x, y - 6., width, 1.), 0., LINE);
            let preview = format!(
                "“{}{}”",
                r.preview,
                if r.preview.chars().count() == 260 {
                    "…"
                } else {
                    ""
                }
            );
            y = wrapped(self.c, &preview, x, y + 21., width, 16., INK) + 6.;
            for info in m
                .credit
                .iter()
                .chain(
                    m.license
                        .iter()
                        .filter(|lic| !m.credit.as_ref().is_some_and(|c| c.contains(lic.as_str()))),
                )
                .chain(m.source.iter())
            {
                y = wrapped(self.c, info, x, y, width, 13., FAINT);
            }
            for dep in &m.dependencies {
                y = wrapped(
                    self.c,
                    &format!(
                        "{}   {} {}",
                        self.t("Requires", "Benötigt", "Requīrit"),
                        dep.id,
                        dep.requirement
                    ),
                    x,
                    y,
                    width,
                    14.,
                    BLUE,
                )
            }
            actions[0] = (
                BrowseTab(page.destination),
                self.tab_name(page.destination).to_owned(),
            );
            if !s.busy {
                if let Some(doc) = doc
                    && !update
                {
                    actions[1] = (
                        Shelf(doc),
                        self.t("View in Local", "Lokal anzeigen", "Ad locālia")
                            .into(),
                    );
                    if s.docs[doc]
                        .source
                        .package()
                        .is_some_and(|p| p.publication.is_some())
                    {
                        actions[1] = (Study(doc), self.t("Study", "Studieren", "Studē").into());
                    }
                } else {
                    match store.plan(i) {
                        Ok(plan) => {
                            for item in plan.iter().skip(1) {
                                y = wrapped(
                                    self.c,
                                    &format!("+ {}   {}", item.meta.title, item.meta.version),
                                    x,
                                    y,
                                    width,
                                    14.,
                                    BLUE,
                                );
                            }
                            let label = if update {
                                self.t("Update", "Aktualisieren", "Renovā")
                            } else {
                                self.t("Install", "Installieren", "Īnstallā")
                            };
                            actions[1] = (
                                Install(i),
                                format!(
                                    "{label}  ·  {}",
                                    size(plan.iter().map(|item| item.bytes).sum())
                                ),
                            );
                        }
                        Err(e) => y = wrapped(self.c, &e.to_string(), x, y, width, 14., RED),
                    }
                }
            }
        } else {
            let rows = page.results(store);
            let status = if s.busy {
                self.t("Refreshing…", "Aktualisiere…", "Renovātur…")
                    .to_string()
            } else if store.index.revision == 0 {
                self.t("Offline", "Offline", "Sine rēte").to_string()
            } else {
                format!(
                    "{}  {}    ·    {}  {}",
                    self.t("Catalog", "Katalog", "Index"),
                    store.index.revision,
                    self.t("Results", "Treffer", "Inventā"),
                    rows.len()
                )
            };
            self.c.unclip();
            self.c
                .text(UiFont, 12., x, area.1 + area.3 + 32., &status, FAINT);
            self.c.clip(area);
            if rows.is_empty() {
                let text = if s.busy {
                    self.t(
                        "Refreshing catalog…",
                        "Aktualisiere Katalog…",
                        "Index renovātur…",
                    )
                } else if store.index.revision == 0 {
                    self.t(
                        "Catalog unavailable. Refresh to try again.",
                        "Katalog nicht verfügbar. Erneut laden.",
                        "Index deest. Renovā.",
                    )
                } else if page.destination == Destination::Discover
                    || store
                        .index
                        .resources
                        .iter()
                        .enumerate()
                        .any(|(i, _)| store.updates(i))
                    || page.language.is_some()
                    || page.target_language.is_some()
                    || !page.filter.is_empty()
                {
                    if page.destination == Destination::Updates {
                        self.t(
                            "No updates in this section",
                            "Keine Updates in dieser Rubrik",
                            "Nihil novī",
                        )
                    } else {
                        self.t("No matching resources", "Keine Treffer", "Nihil inventum")
                    }
                } else {
                    self.t(
                        "All installed resources are up to date.",
                        "Alle Werke sind aktuell.",
                        "Omnia opera renovāta sunt.",
                    )
                };
                y = wrapped(self.c, text, x, y + 29., width, 16., FAINT);
            }
            for group in rows {
                let i = group.primary;
                let r = &entries[i];
                let m = &r.meta;
                let row = Rect(
                    x,
                    y,
                    width,
                    if group.translations.is_empty() {
                        85.
                    } else {
                        75.
                    },
                );
                y += row.3;
                for child in group.translations {
                    let status = self.release_status(s, child).0;
                    y = self.translation_link(
                        area,
                        y,
                        &entries[child].meta,
                        Listing(child),
                        &status,
                    );
                }
                y += 1.;
                if y < area.1 || row.1 >= area.1 + area.3 {
                    continue;
                }
                if self.clipped_hit(row, area, Listing(i)) {
                    self.c.fill(row, 0., 0xf4ecdc)
                }
                let (status, color) = self.release_status(s, i);
                let sw = self.c.width(UiFont, 12., &status);
                self.c.text(
                    UiFont,
                    12.,
                    x + width - sw - 26.,
                    row.1 + 26.,
                    &status,
                    color,
                );
                self.c
                    .icon(AHEAD, x + width - 18., row.1 + 14., 15., 1.6, FAINT);
                self.c.clip(Rect(x, area.1, width - sw - 36., area.3));
                self.c.text(Roman, 18., x + 3., row.1 + 27., &m.title, INK);
                self.c.clip(area);
                let detail = format!(
                    "{}   ·   {}   ·   {}",
                    self.direction(m),
                    self.kind_name(m.kind),
                    m.translator.as_ref().unwrap_or(&m.author)
                );
                self.c.text(UiFont, 13., x + 3., row.1 + 49., &detail, BLUE);
                let rights = format!(
                    "v{}   ·   {}",
                    m.version,
                    m.license.as_deref().unwrap_or("")
                );
                self.c
                    .text(UiFont, 12., x + 3., row.1 + 69., &rights, FAINT);
                self.c.fill(Rect(x, y - 1., width, 1.), 0., LINE);
            }
        }
        (y, actions)
    }
}

impl Ui<'_> {
    pub(super) fn language_name<'a>(&self, name: &'a str) -> &'a str {
        match name {
            "Latin" => self.t("Latin", "Latein", "Latīna"),
            "Ancient Greek" => self.t("Ancient Greek", "Altgriechisch", "Graeca antīqua"),
            "English" => self.t("English", "Englisch", "Anglica"),
            "German" => self.t("German", "Deutsch", "Germānica"),
            _ => name,
        }
    }

    pub(super) fn reference_name(&self, d: &Document) -> String {
        let Some(p) = d.source.package() else {
            return d.title.clone();
        };
        format!("{}  ·  {}", self.direction(&p.meta), d.title)
    }

    pub(super) fn direction(&self, m: &crate::packages::Metadata) -> String {
        m.languages()
            .map(|l| self.language_name(l))
            .collect::<Vec<_>>()
            .join(" → ")
    }

    pub(super) fn language_filters(&mut self, page: &Page, area: Rect) {
        let target = match page.section() {
            Resource::Dictionary => self.t("Definitions", "Definitionen", "Dēfīnītiōnēs"),
            Resource::Grammar | Resource::Script => {
                self.t("Explanations", "Erklärungen", "Explicātiōnēs")
            }
            _ => self.t("Read in", "Lesen auf", "Versiō"),
        };
        let width = area.2 * 0.5;
        self.c.fill(
            Rect(area.0 + width, area.1 + 5., 1., area.3 - 10.),
            0.,
            LINE,
        );
        for (offset, menu, label, selected) in [
            (
                0.,
                6,
                self.t("Study", "Lernsprache", "Studium"),
                &page.language,
            ),
            (width, 11, target, &page.target_language),
        ] {
            let r = Rect(area.0 + offset + 1., area.1, width - 2., area.3);
            if self.hit(r, Menu(menu)) {
                self.c.fill(r, 0., SELECT);
            }
            let value = selected
                .as_deref()
                .map(|l| self.language_name(l))
                .unwrap_or(self.t("Any", "Alle", "Omnēs"));
            let label_width = self.c.width(UiFont, 12., label);
            let mut x = r.0 + 7.;
            self.c.clip(Rect(r.0, r.1, r.2 - 23., r.3));
            if label_width + self.c.width(UiFont, 13., value) + 44. <= width {
                self.c.text(UiFont, 12., x, r.1 + 19., label, FAINT);
                x += label_width + 10.;
            }
            self.c.text(UiFont, 13., x, r.1 + 19., value, BLUE);
            self.c.unclip();
            self.c.icon(CHEV, r.0 + r.2 - 19., r.1 + 8., 13., 1.5, BLUE);
        }
    }
}
