// SPDX-License-Identifier: MPL-2.0
use super::*;

enum Row {
    Item(String, Action),
    Rule,
    Heading(&'static str),
    Info(String),
}
use Row::*;

impl Row {
    fn height(&self) -> f32 {
        match self {
            Item(..) => 31.,
            Rule => 11.,
            Info(_) => 31.,
            Heading(_) => 23.,
        }
    }
}

fn shortcut(action: Action) -> Option<&'static str> {
    let (mac, other) = match action {
        File => ("Cmd+O", "Ctrl+O"),
        Paste => ("Cmd+V", "Ctrl+V"),
        Copy => ("Cmd+C", "Ctrl+C"),
        Annotate => ("Cmd+N", "Ctrl+N"),
        QuoteInNotebook => ("Cmd+Shift+N", "Ctrl+Shift+N"),
        UndoSection => ("Cmd+Z", "Ctrl+Z"),
        _ => return None,
    };
    Some(if cfg!(target_os = "macos") {
        mac
    } else {
        other
    })
}

impl Ui<'_> {
    pub(super) fn bar(&mut self, w: f32, selected: Option<usize>, name: &str) -> [f32; 6] {
        self.c.fill(Rect(0., 0., w, 37.), 0., PAPER);
        self.c.fill(Rect(0., 36., w, 1.), 0., LINE);
        self.c.text(Italic, 17., 19., 24., "LanguageOS", INK);
        let names = [
            (0, self.t("File", "Datei", "Acta")),
            (1, self.t("Study", "Studium", "Studium")),
            (4, self.t("Notes", "Notizen", "Notae")),
            (2, self.t("Window", "Fenster", "Fenestra")),
            (3, self.t("Appearance", "Darstellung", "Aspectus")),
        ];
        let version = concat!("v", env!("CARGO_PKG_VERSION"));
        let vx = 19. + self.c.width(Italic, 17., "LanguageOS") + 8.;
        let version_width = self.c.width(UiFont, 11., version);
        let badge = Rect(vx - 4., 3., version_width + 10., 31.);
        if self.hit(badge, WhatsNew) {
            self.c.fill(badge, 0., SELECT);
        }
        self.c.text(UiFont, 11., vx, 23., version, BLUE);
        let mut x = vx + version_width + 10.;
        let inset = if w < 960. { 6. } else { 15. };
        let mut offsets = [0.; 6];
        for (i, name) in names {
            let width = self.c.width(UiFont, 14., name) + 2. * inset + 1.;
            offsets[i] = x;
            let r = Rect(x, 3., width, 31.);
            if self.hit(r, Menu(i)) || selected == Some(i) {
                self.c.fill(r, 0., SELECT)
            }
            self.c.text(UiFont, 14., x + inset, 24., name, INK);
            x += width
        }
        let label = self.name(Books);
        let width = self.c.width(UiFont, 14., label) + 31.;
        let label_account = if let Some(code) = &self.account.code {
            code.as_str()
        } else if self.account.connecting() {
            "Connecting…"
        } else if let Some(name) = &self.account.name {
            name.as_str()
        } else {
            self.t("Account", "Konto", "Ratiō")
        };
        let account_width = (self.c.width(UiFont, 14., label_account) + 39.)
            .clamp(76., 146.)
            .min((w - x - width - 85.).max(38.));
        let account = Rect(w - account_width - 7., 3., account_width, 31.);
        if self.hit(account, Menu(12)) || selected == Some(12) {
            self.c.fill(account, 0., SELECT);
        }
        self.c
            .clip(Rect(account.0 + 4., 3., account_width - 26., 31.));
        self.c.text(
            UiFont,
            14.,
            account.0 + 7.,
            24.,
            label_account,
            if self.account.name.is_some() {
                BLUE
            } else {
                INK
            },
        );
        self.c.unclip();
        self.c.icon(CHEV, w - 28., 12., 14., 1.5, BLUE);
        self.c.fill(Rect(account.0 - 4., 10., 1., 17.), 0., LINE);
        let w = account.0 - 1.;
        let desk_label = format!("{}  ·  {}", self.t("Desk", "Tisch", "Mēnsa"), name);
        let span = (self.c.width(UiFont, 14., &desk_label) + 50.)
            .min(234.)
            .min((w - x - width - 16.).max(78.));
        let desk = Rect(w - span - 8., 3., span, 31.);
        offsets[5] = desk.0;
        if self.hit(desk, Menu(5)) || selected == Some(5) {
            self.c.fill(desk, 0., SELECT);
        }
        self.c.clip(Rect(desk.0 + 9., desk.1, span - 36., desk.3));
        self.c
            .text(UiFont, 14., desk.0 + 10., 24., &desk_label, INK);
        self.c.unclip();
        self.c.icon(CHEV, w - 32., 12., 14., 1.5, BLUE);
        let center = (x + desk.0) * 0.5;
        let rect = Rect(center - width / 2., 3., width, 31.);
        if self.hit(rect, Library) {
            self.c.fill(rect, 0., SELECT);
        }
        self.c.center(UiFont, 14., center, 24., label, RED);
        offsets
    }

    fn rows(&self, m: usize, s: &Session) -> Vec<Row> {
        let reader = s.windows.iter().rev().find(|w| w.kind == Reader);
        let item = |name: &str, action| Item(name.to_owned(), action);
        match m {
            12 => {
                let mut rows = vec![];
                if let Some(name) = &self.account.name {
                    rows.extend([
                        Info(name.clone()),
                        Rule,
                        item(
                            self.t("My submissions…", "Meine Beiträge…", "Opera mea…"),
                            Submissions,
                        ),
                        item(self.t("Sign out", "Abmelden", "Exī"), Logout),
                    ]);
                } else if self.account.connecting() {
                    rows.extend([
                        Info("Enter on languageos.org".into()),
                        Info(
                            self.account
                                .code
                                .clone()
                                .unwrap_or_else(|| "Connecting…".into()),
                        ),
                        Rule,
                        item("Cancel sign-in", Logout),
                    ]);
                } else {
                    rows.extend([
                        item(self.t("Sign in…", "Anmelden…", "Intrā…"), Login(false)),
                        item(
                            self.t("Create account…", "Konto erstellen…", "Ratiō nova…"),
                            Login(true),
                        ),
                    ]);
                }
                if !self.account.notice.is_empty() {
                    rows.push(Rule);
                    rows.push(Info(self.account.notice.clone()));
                }
                rows
            }
            5 => {
                let mut rows = vec![
                    item(
                        self.t("New Desk…", "Neuer Tisch…", "Mēnsa nova…"),
                        NameDesk(true),
                    ),
                    item(
                        self.t("Rename Desk…", "Tisch umbenennen…", "Nōmen mūtā…"),
                        NameDesk(false),
                    ),
                ];
                if s.parked_main.is_some() {
                    rows.push(item(
                        self.t("Delete Desk…", "Tisch löschen…", "Mēnsam dēlē…"),
                        DeleteDesk,
                    ));
                }
                rows.push(Rule);
                rows.push(Item(s.name.clone(), SwitchDesk(s.parked.len())));
                rows.extend(
                    s.parked
                        .iter()
                        .enumerate()
                        .map(|(i, p)| Item(p.name.clone(), SwitchDesk(i))),
                );
                rows
            }
            0 => {
                let mut rows = vec![
                    item(self.t("Open text…", "Text öffnen…", "Textum aperī…"), File),
                    item(
                        self.t(
                            "Read from clipboard",
                            "Aus Zwischenablage lesen",
                            "Textum inserē",
                        ),
                        Paste,
                    ),
                    item(
                        self.t("Add package…", "Paket hinzufügen…", "Librum adde…"),
                        AddPackage,
                    ),
                    Rule,
                    item(
                        self.t("New book…", "Neues Buch…", "Liber novus…"),
                        Author(None),
                    ),
                ];
                if let Some(w) = reader {
                    rows.push(item(
                        self.t(
                            "Create translation…",
                            "Übersetzung erstellen…",
                            "Versiō nova…",
                        ),
                        Translate(w.doc),
                    ));
                    if s.docs[w.doc].source.draft().is_some() {
                        rows.push(item(
                            self.t(
                                "Edit or share draft…",
                                "Entwurf bearbeiten oder exportieren…",
                                "Librum mūtā aut ēmitte…",
                            ),
                            Author(Some(w.doc)),
                        ));
                    }
                }
                rows.extend([Rule, item(self.name(News), WhatsNew)]);
                #[cfg(feature = "desktop")]
                rows.push(item(
                    self.t(
                        "Check for Updates…",
                        "Nach Updates suchen…",
                        "Novam versiōnem quaere…",
                    ),
                    CheckUpdates,
                ));
                rows
            }
            1 => {
                let mut rows = vec![
                    item(self.name(Dictionary), Open(Dictionary)),
                    item(self.name(Grammar), Open(Grammar)),
                    Rule,
                    item(
                        self.t("Copy selection", "Auswahl kopieren", "Verba exscrībe"),
                        Copy,
                    ),
                    item(
                        self.t("Copy reference", "Verweis kopieren", "Locum exscrībe"),
                        CopyReference,
                    ),
                ];
                if let Some(key) = s.course.as_ref() {
                    rows.push(Rule);
                    rows.extend(s.docs.iter().enumerate().filter_map(|(id, d)| {
                        let tool = d.source.package()?.component.as_ref()?;
                        (&tool.parent == key).then(|| Item(d.title.clone(), CourseTool(id)))
                    }));
                }
                if reader.is_some_and(|w| w.layout.aligned && !s.docs[w.doc].corrections.is_empty())
                {
                    rows.push(Rule);
                    rows.push(item(
                        self.t(
                            "Undo section move",
                            "Abschnitt zurücksetzen",
                            "Motum locī rescinde",
                        ),
                        UndoSection,
                    ));
                }
                rows
            }
            4 => vec![
                item(self.name(Notebook), Open(Notebook)),
                item(
                    self.t(
                        "Quote in notebook",
                        "Im Notizbuch zitieren",
                        "In commentāriōs exscrībe",
                    ),
                    QuoteInNotebook,
                ),
                Rule,
                item(
                    self.t("Annotate selection…", "Auswahl kommentieren…", "Adnotā…"),
                    Annotate,
                ),
                item(
                    self.t("Next annotation", "Nächste Anmerkung", "Adnotātiō proxima"),
                    NextNote,
                ),
                Rule,
                item(
                    self.t("New sticky note", "Neue Haftnotiz", "Schedula nova"),
                    NewSlip,
                ),
                item(
                    self.t(
                        "Sticky note from selection",
                        "Haftnotiz aus Auswahl",
                        "Verba in schedulam exscrībe",
                    ),
                    QuoteSlip,
                ),
            ],
            2 => {
                let mut rows = vec![item(
                    self.t("Arrange windows", "Fenster anordnen", "Ōrdinā"),
                    Arrange,
                )];
                if !s.windows.is_empty() {
                    rows.push(Rule);
                }
                for (i, w) in s.windows.iter().enumerate().rev() {
                    let label = if let Some(i) = w.resource {
                        self.reference_name(&s.docs[i])
                    } else if let Some(v) = &w.notebook {
                        format!(
                            "{}  ·  {}",
                            s.notebooks[v.book].title,
                            s.notebooks[v.book].chapters[v.chapter].title
                        )
                    } else if w.kind == Reader {
                        s.docs[w.doc].display_title()
                    } else if w.kind == Books || w.query().is_empty() {
                        self.name(w.kind).to_owned()
                    } else {
                        format!("{}  ·  {}", self.name(w.kind), w.query())
                    };
                    rows.push(Item(label, Bring(i)))
                }
                rows
            }
            3 => vec![
                Heading(self.t("Desk", "Schreibtisch", "Mēnsa")),
                item(
                    self.t("Dark Leather", "Dunkles Leder", "Corium fuscum"),
                    Appearance(Skin::DarkLeather),
                ),
                item(
                    self.t("Slate Leather", "Schiefergraues Leder", "Corium glaucum"),
                    Appearance(Skin::SlateLeather),
                ),
                item(
                    self.t("Light Oak", "Helle Eiche", "Quercus clāra"),
                    Appearance(Skin::LightOak),
                ),
                item("Scholar", Appearance(Skin::Scholar)),
                Rule,
                Heading(self.t(
                    "Scholar background",
                    "Scholar-Hintergrund",
                    "Color scholāris",
                )),
                item(self.t("Warm", "Warm", "Calidus"), Ground(WARM)),
                item(self.t("Sand", "Sand", "Harēna"), Ground(SAND)),
                item(self.t("Cool", "Kühl", "Frīgidus"), Ground(COOL)),
                Item(
                    format!(
                        "{}  #{:06X}…",
                        self.t("Custom", "Eigene Farbe", "Color"),
                        s.scholar_bg
                    ),
                    CustomGround,
                ),
                Rule,
                Heading(self.t("Interface language", "Menüsprache", "Lingua interfacieī")),
                item("English", Locale(0)),
                item("Deutsch", Locale(1)),
                item("Latīna", Locale(2)),
            ],
            6 | 11 => {
                let choose = if m == 6 { Language } else { TargetLanguage };
                let mut rows = vec![item(
                    self.t("All languages", "Alle Sprachen", "Omnēs linguae"),
                    choose(usize::MAX),
                )];
                let counts = s.language_counts(m == 11);
                let query = self.language_search;
                rows.insert(
                    0,
                    Info(if query.is_empty() {
                        self.t("Type to search…", "Sprache suchen…", "Quaere…")
                            .into()
                    } else {
                        format!("⌕   {query}")
                    }),
                );
                rows.push(Rule);
                for (i, l) in s.languages(m == 11).iter().enumerate() {
                    if crate::languages::matches(l, query) {
                        rows.push(Item(
                            format!(
                                "{}    ·    {}",
                                crate::languages::label(l, self.lang),
                                counts[l]
                            ),
                            choose(i),
                        ));
                    }
                }
                rows
            }
            7 => {
                let Some(win) = s.windows.last() else {
                    return vec![];
                };
                let kind = win.kind.resource();
                let mut rows: Vec<_> = s
                    .docs
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| d.source.package().is_some_and(|p| win.kind.accepts(p)))
                    .map(|(i, d)| Item(self.reference_name(d), PickResource(i)))
                    .collect();
                if !rows.is_empty() {
                    rows.push(Rule);
                }
                rows.push(Item(
                    format!(
                        "{}  ·  {}",
                        self.tab_name(Destination::Discover),
                        self.category_name(kind)
                    ),
                    FindResources(kind),
                ));
                rows
            }
            8 => {
                let Some(win) = s.windows.last() else {
                    return vec![];
                };
                win.topics(&s.docs)
                    .iter()
                    .enumerate()
                    .map(|(i, t)| Item(format!("{}  ·  {}", t.label, t.title), Guide(Some(i))))
                    .collect()
            }
            9 | 10 => {
                let Some(view) = s.windows.last().and_then(|w| w.notebook.as_ref()) else {
                    return vec![];
                };
                if m == 9 {
                    let mut rows = vec![
                        item(
                            self.t("New notebook…", "Neues Notizbuch…", "Commentāriī novī…"),
                            NameNotebook(true),
                        ),
                        item(
                            self.t("Rename notebook…", "Notizbuch umbenennen…", "Nōmen mūtā…"),
                            NameNotebook(false),
                        ),
                        Rule,
                    ];
                    rows.extend(
                        s.notebooks
                            .iter()
                            .enumerate()
                            .map(|(i, b)| Item(b.title.clone(), PickNotebook(i))),
                    );
                    rows
                } else {
                    let mut rows = vec![
                        item(
                            self.t("New chapter…", "Neues Kapitel…", "Caput novum…"),
                            NameChapter(true),
                        ),
                        item(
                            self.t("Rename chapter…", "Kapitel umbenennen…", "Nōmen mūtā…"),
                            NameChapter(false),
                        ),
                        Rule,
                    ];
                    rows.extend(
                        s.notebooks[view.book]
                            .chapters
                            .iter()
                            .enumerate()
                            .map(|(i, c)| Item(c.title.clone(), PickChapter(i))),
                    );
                    rows
                }
            }
            _ => vec![],
        }
    }

    pub(super) fn menu(
        &mut self,
        m: usize,
        x: f32,
        s: &Session,
        screen: [f32; 2],
        offset: f32,
    ) -> f32 {
        let rows = self.rows(m, s);
        let width = match m {
            6 | 11 | 12 => 312.,
            7 => 366.,
            8 => 385.,
            0 | 1 | 4 => 304.,
            _ => 284.,
        };
        let x = x.min(screen[0] - width - 10.);
        let full = rows.iter().map(Row::height).sum::<f32>();
        let height = full.min(screen[1] - 60.);
        let limit = full - height;
        let offset = offset.clamp(0., limit);
        let top = if (6..12).contains(&m) {
            (s.windows.last().map_or(42., |w| w.rect.1)
                + match m {
                    6 | 11 => 169.,
                    7 | 9 => 37.,
                    _ => 70.,
                })
            .min(screen[1] - height - 18.)
            .max(42.)
        } else {
            42.
        };
        self.skin.popup(self.c, Rect(x, top, width, height + 12.));
        let area = Rect(x + 5., top + 6., width - 10., height);
        if limit > 0. {
            self.c.fill(
                Rect(
                    x + width - 4.,
                    area.1 + offset * height / full,
                    2.,
                    height * height / full,
                ),
                1.,
                FAINT,
            );
        }
        let reader = s.windows.iter().rev().find(|w| w.kind == Reader);
        // Reserve the checkmark column for the entire menu, including unselected rows.
        let left = x + if matches!(m, 2 | 3 | 5 | 6 | 7 | 9 | 10 | 11) {
            31.
        } else {
            16.
        };
        let mut y = area.1 - offset;
        for row in rows {
            let y0 = y;
            y += row.height();
            if y <= area.1 {
                continue;
            }
            if y0 >= area.1 + height {
                break;
            }
            self.c.clip(area);
            match row {
                Rule => self
                    .c
                    .fill(Rect(x + 12., y0 + 5., width - 24., 1.), 0., LINE),
                Info(name) => self.c.text(UiFont, 14., x + 16., y0 + 20., &name, BLUE),
                Heading(name) => self.c.text(UiFont, 12., x + 16., y0 + 16., name, FAINT),
                Item(label, action) => {
                    let enabled = match action {
                        Copy | QuoteSlip => {
                            s.can_quote() || reader.is_some_and(|w| w.span.is_some())
                        }
                        CopyReference | Annotate => reader.is_some_and(|w| w.span.is_some()),
                        QuoteInNotebook => s.can_quote(),
                        NextNote => reader.is_some_and(|w| !s.docs[w.doc].notes.is_empty()),
                        _ => true,
                    };
                    let checked = match action {
                        SwitchDesk(i) => i == s.parked.len(),
                        Locale(i) => s.lang == i,
                        Appearance(skin) => s.skin == skin,
                        Ground(bg) => s.skin == Skin::Scholar && s.scholar_bg == bg,
                        CustomGround => {
                            s.skin == Skin::Scholar && !matches!(s.scholar_bg, WARM | SAND | COOL)
                        }
                        Language(i) | TargetLanguage(i) => {
                            let target = m == 11;
                            s.windows
                                .last()
                                .and_then(|w| w.browser.as_ref())
                                .is_some_and(|b| {
                                    let selected = if target {
                                        &b.current.target_language
                                    } else {
                                        &b.current.language
                                    };
                                    selected.as_ref() == s.languages(target).get(i)
                                })
                        }
                        PickResource(i) => s.windows.last().and_then(|w| w.resource) == Some(i),
                        PickNotebook(i) => s
                            .windows
                            .last()
                            .and_then(|w| w.notebook.as_ref())
                            .is_some_and(|v| v.book == i),
                        PickChapter(i) => s
                            .windows
                            .last()
                            .and_then(|w| w.notebook.as_ref())
                            .is_some_and(|v| v.chapter == i),
                        Bring(i) => i + 1 == s.windows.len(),
                        _ => false,
                    };
                    let rect = Rect(area.0, y0, area.2, 30.);
                    if enabled && self.clipped_hit(rect, area, action) {
                        self.c.fill(rect, 0., 0xf2e6d2)
                    }
                    if checked {
                        self.c
                            .icon("M4 12L10 18L21 6", x + 11., y0 + 8., 14., 2.2, RED);
                    }
                    let swatch = match action {
                        Appearance(skin) => Some(skin.color(s.scholar_bg)),
                        Ground(color) => Some(color),
                        CustomGround => Some(s.scholar_bg),
                        _ => None,
                    };
                    let color = if enabled { INK } else { 0xa39c93 };
                    let mut right = x + width - 15.;
                    if let Some(color) = swatch {
                        self.c.fill(Rect(right - 16., y0 + 7., 16., 16.), 1., color);
                        right -= 26.;
                    } else if let Some(key) = shortcut(action) {
                        right -= self.c.width(UiFont, 12., key);
                        self.c.text(
                            UiFont,
                            12.,
                            right,
                            y0 + 20.,
                            key,
                            if enabled { FAINT } else { color },
                        );
                        right -= 8.;
                    }
                    self.c.clip(Rect(left, area.1, right - left, height));
                    self.c.text(UiFont, 14., left, y0 + 20., &label, color);
                }
            }
            self.c.unclip();
        }
        limit
    }
}
