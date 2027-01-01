// SPDX-License-Identifier: MPL-2.0
use super::*;
impl Ui<'_> {
    pub(super) fn help(&mut self, s: &Session, [w, h]: [f32; 2]) {
        let Some(hit) = self.hits.iter().rev().find(|r| r.rect.contains(self.mouse)) else {
            return;
        };
        let win = hit.window.and_then(|i| s.windows.get(i));
        let label = match hit.action {
            Login(false) => "Sign in on languageos.org",
            Login(true) => "Create an account on languageos.org",
            Logout => "Disconnect this Desk",
            Submissions => "View submissions on the website",
            FinishWritten => "Mark all nonempty passages finished in this draft",
            ConfirmHuman => "Confirm there is no AI-generated material",
            Submit => "Send this edition to the Library editors",
            PickLanguage(..) => "Select this language",
            #[cfg(target_os = "ios")]
            LibraryKeyboard => return,
            Raise | Word(_) | Move | MoveSlip(_) | BookField(_) => return,
            QuoteInNotebook => self.t(
                "Keep the selection with a link to its source",
                "Auswahl mit Quellenangabe speichern",
                "Verba cum fonte servā",
            ),
            ReferenceWord(..)
                if s.slips.is_empty() && !s.windows.iter().any(|w| w.kind == Notebook) =>
            {
                return;
            }
            ReferenceWord(..) => self.t(
                "Drag selected text to a notebook or sticky note",
                "Auswahl ins Notizbuch oder auf eine Haftnotiz ziehen",
                "Verba ēlige et in commentāriōs trahe",
            ),
            Menu(9) | PickNotebook(_) | NameNotebook(_) => self.t(
                "Choose or name a notebook",
                "Notizbuch wählen oder benennen",
                "Commentāriōs ēlige",
            ),
            Menu(10) | PickChapter(_) | NameChapter(_) => self.t(
                "Choose or name a chapter",
                "Kapitel wählen oder benennen",
                "Caput ēlige",
            ),
            PageText => return,
            ChapterMatch(..) => self.t("Go to this passage", "Zur Textstelle", "Ad locum"),
            OpenCitation(..) => self.t("Open the source", "Quelle öffnen", "Fontem aperī"),
            SearchNotebook => self.t(
                "Search all chapters",
                "Alle Kapitel durchsuchen",
                "Omnia capita quaere",
            ),
            ClearNotebookSearch => self.t("Clear search", "Suche löschen", "Quaestiōnem dēlē"),
            Resize => self.t("Resize window", "Fenstergröße ändern", "Magnitūdinem mūtā"),
            ResizeSlip(_) | ResizeSlipTop(_) => self.t(
                "Resize sticky note",
                "Größe der Haftnotiz ändern",
                "Magnitūdinem schedulae mūtā",
            ),
            Close => self.t("Close window", "Fenster schließen", "Fenestram claude"),
            Focus => self.t(
                "Toggle focus view",
                "Fokusansicht umschalten",
                "Fenestram amplificā",
            ),
            Zoom(n) if n > 0 => self.t("Larger type", "Schrift vergrößern", "Litterās augē"),
            Zoom(_) => self.t("Smaller type", "Schrift verkleinern", "Litterās minue"),
            Open(_) => self.t(
                "Open a reference window",
                "Nachschlagewerk öffnen",
                "Librum aperī",
            ),
            Duplicate => self.t(
                "Duplicate this window",
                "Weitere Ansicht öffnen",
                "Aliam fenestram aperī",
            ),
            Arrange => self.t("Arrange windows", "Fenster anordnen", "Fenes trās ōrdinā"),
            Category(_) => self.t("Filter by resource type", "Nach Art filtern", "Genus ēlige"),
            Menu(6) | Language(_) => self.t(
                "Language you are studying",
                "Sprache, die du lernst",
                "Lingua discenda",
            ),
            Menu(11) | TargetLanguage(_) => self.t(
                "Language of translations, definitions and explanations",
                "Sprache der Übersetzungen, Definitionen und Erklärungen",
                "Lingua versiōnum et explicātiōnum",
            ),
            Menu(7) | PickResource(_) => self.t(
                "Choose a reference",
                "Nachschlagewerk wählen",
                "Librum ēlige",
            ),
            Menu(8) | TopicSearch => self.t(
                "Find a topic or section number",
                "Thema oder Abschnitt suchen",
                "Caput quaere",
            ),
            FormCell(..) => self.t("Look up this form", "Form nachschlagen", "Fōrmam quaere"),
            FindResources(_) => self.t(
                "Find references in the Library",
                "In der Bibliothek suchen",
                "In bibliothēcā quaere",
            ),
            Menu(5) | SwitchDesk(_) => self.t("Switch Desks", "Tisch wechseln", "Mēnsam mūtā"),
            DeleteDesk => self.t(
                "Delete the current Desk and its sticky notes",
                "Aktuellen Tisch und seine Haftnotizen löschen",
                "Mēnsam et schedulās dēlē",
            ),
            NameDesk(_) => return,
            Menu(_) => return,
            Locale(_) => self.t(
                "Change the language of menus and controls",
                "Sprache der Menüs und Bedienelemente ändern",
                "Linguam ēlige",
            ),
            Copy => self.t("Copy selected text", "Auswahl kopieren", "Exscrībe"),
            CopyReference => self.t(
                "Copy full citation and selection",
                "Zitat mit Verweis kopieren",
                "Locum et verba exscrībe",
            ),
            Appearance(_) | Ground(_) | CustomGround => self.t(
                "Change Desk appearance",
                "Darstellung ändern",
                "Aspectum mūtā",
            ),
            Guide(Some(_)) => self.t(
                "Browse grammar topics",
                "Grammatikthemen lesen",
                "Grammaticam lege",
            ),
            Guide(None) => self.t("Show word forms", "Wortformen anzeigen", "Fōrmās ostende"),
            NewSlip => self.t(
                "Write a sticky note for the Desk",
                "Neue Haftnotiz",
                "Schedulam scrībe",
            ),
            ClipTable(_) => self.t(
                "Drag to a notebook or the Desk. Click for a sticky note.",
                "Ins Notizbuch oder auf den Schreibtisch ziehen. Klick für Haftnotiz.",
                "In commentāriōs aut ad mēnsam trahe. Preme ut schedulam faciās.",
            ),
            QuoteSlip => self.t(
                "Copy this quotation to a sticky note",
                "Zitat als Haftnotiz übernehmen",
                "Locum excerpe",
            ),
            Extract(..) => self.t(
                "Create a sticky note from this entry",
                "Ergebnis auf Haftnotiz kopieren",
                "In schedulam exscrībe",
            ),
            SlipText(_) | KeepSlip | RemoveSlip(_) => return,
            SlipCitation(..) => self.t("Open the source", "Quelle öffnen", "Fontem aperī"),
            CloseSlip(_) => self.t(
                "Remove sticky note",
                "Haftnotiz entfernen",
                "Schedulam dēlē",
            ),
            WhatsNew => self.t("What’s New", "Neuigkeiten", "Quid novī?"),
            RefreshNews => self.t(
                "Refresh news",
                "Neuigkeiten aktualisieren",
                "Nūntiōs renovā",
            ),
            NewsList(_) => self.t(
                "Show or hide the editions",
                "Ausgaben ein- oder ausblenden",
                "Ēditiōnēs ostende aut cēlā",
            ),
            NewsLink(_, Some(_)) => self.t("View edition", "Ausgabe ansehen", "Ēditiōnem inspice"),
            NewsLink(_, None) => self.t(
                "Open on languageos.org",
                "Auf languageos.org öffnen",
                "Apud languageos.org aperī",
            ),
            CheckUpdates => self.t(
                "Check for a new version of LanguageOS",
                "Nach einer neuen LanguageOS-Version suchen",
                "Novam LanguageOS versiōnem quaere",
            ),
            File => self.t("Open a UTF-8 text", "UTF-8-Text öffnen", "Textum aperī"),
            Paste => self.t(
                "Read from clipboard",
                "Aus Zwischenablage lesen",
                "Textum inserē",
            ),
            Bring(_) => self.t(
                "Bring window to front",
                "Fenster nach vorne holen",
                "Fenestram ostende",
            ),
            Library => self.t("Open Library", "Bibliothek öffnen", "Librōs quaere"),
            Record => self.t(
                "Toggle edition and rights details",
                "Ausgabe und Rechte anzeigen",
                "Dē librō",
            ),
            Shelf(_) => self.t(
                "View details and translations",
                "Details und Übersetzungen",
                "Versiōnēs ostende",
            ),
            Volume(_) => self.t("Choose a book", "Buch auswählen", "Librum ēlige"),
            Contents => self.t("Go to a chapter", "Kapitel auswählen", "Caput ēlige"),
            DismissPicker | Cancel => self.t("Cancel", "Abbrechen", "Redī"),
            Home => self.t(
                "Return to Library books",
                "Zu den Büchern der Bibliothek",
                "Ad bibliothēcam redī",
            ),
            Navigate(-1) | History(-1) => self.t("Back", "Zurück", "Retrō"),
            Navigate(_) | History(_) => self.t("Forward", "Vorwärts", "Porrō"),
            BrowseTab(Destination::Mine) => self.t(
                "Browse downloads, imports and drafts",
                "Downloads, Importe und Entwürfe",
                "Opera īnstallāta",
            ),
            BrowseTab(Destination::Discover) => self.t(
                "Browse the online Library",
                "Katalog durchsuchen",
                "Indicem percurre",
            ),
            BrowseTab(Destination::Updates) => self.t(
                "Check available releases",
                "Neue Versionen ansehen",
                "Ēditiōnēs novae",
            ),
            Listing(_) => self.t(
                "Inspect this release",
                "Version ansehen",
                "Ēditiōnem inspice",
            ),
            Install(_) => self.t(
                "Install this release and its dependencies",
                "Mit Abhängigkeiten installieren",
                "Opera necessāria īnstallā",
            ),
            Refresh => self.t(
                "Refresh the catalog and local resources",
                "Katalog und Werke aktualisieren",
                "Indicem renovā",
            ),
            AddPackage => self.t(
                "Register a package folder in place",
                "Paketordner verknüpfen",
                "Librum adde",
            ),
            Author(None) => self.t(
                "Create a local edition",
                "Lokale Ausgabe erstellen",
                "Librum fac",
            ),
            Author(Some(_)) => self.t(
                "Edit metadata, rights and sharing",
                "Metadaten, Rechte und Export",
                "Dē librō",
            ),
            Translate(_) => self.t(
                "Start a private translation",
                "Eigene Übersetzung beginnen",
                "Verte",
            ),
            CourseTool(_) => self.t(
                "Open this course resource",
                "Kursmaterial öffnen",
                "Librum aperī",
            ),
            CourseSource(_) => self.t(
                "Show this passage in the book",
                "Im Buch anzeigen",
                "Locum in librō ostende",
            ),
            Study(_) => self.t(
                "Open or resume the study Desk with references",
                "Mit Nachschlagewerken öffnen",
                "Cum librīs aperī",
            ),
            Parallel(_, _) => self.t("Open beside this edition", "Daneben öffnen", "Iuxtā aperī"),
            AlignSection(_) if win.is_some_and(|w| !w.layout.aligned) => self.t(
                "Bring this section to the top",
                "Abschnitt oben anzeigen",
                "Locum ostende",
            ),
            AlignSection(pos)
                if win
                    .and_then(|w| s.docs[w.doc].alignment()?.at(pos))
                    .is_some_and(|seg| seg.fixed) =>
            {
                self.t(
                    "Go to the fixed passage start",
                    "Zum festen Absatzanfang",
                    "Ad initium locī",
                )
            }
            AlignSection(_) => self.t(
                "Click to jump or drag onto the first word",
                "Zum Abschnitt klicken oder auf das erste Wort ziehen",
                "Ad locum ī aut ad prīmum verbum trahe",
            ),
            UndoSection => self.t(
                "Undo the last section move in this translation",
                "Letzte Verschiebung in dieser Übersetzung widerrufen",
                "Ultimum motum in hāc versiōne rescinde",
            ),
            Link if win.is_some_and(|w| w.unmatched) => self.t(
                "No matching passage. Click to unlink.",
                "Keine Entsprechung. Verbindung lösen.",
                "Locus deest. Solve.",
            ),
            Link if win.is_some_and(|w| w.linked) => self.t(
                "Stop following linked editions",
                "Verknüpfung lösen",
                "Nexum solve",
            ),
            Link => self.t(
                "Link navigation with other editions",
                "Navigation mit anderen Ausgaben koppeln",
                "Librōs iunge",
            ),
            BookTab(_) => self.t(
                "View this part of the book record",
                "Abschnitt öffnen",
                "Partem aperī",
            ),
            BookType(_) => self.t("Choose resource type", "Art auswählen", "Genus ēlige"),
            Channel(_) => self.t(
                "Set intended distribution",
                "Vertriebsart auswählen",
                "Modum ēlige",
            ),
            ImportRows => self.t(
                "Load text or numbered sections into this draft",
                "Text oder Abschnitte einlesen",
                "Textum addē",
            ),
            ConfirmRights => self.t(
                "Confirm permission to distribute",
                "Verbreitungsrechte bestätigen",
                "Iūra cōnfirmā",
            ),
            Export => self.t(
                "Save a local package in a folder",
                "Lokales Paket speichern",
                "Librum servā",
            ),
            Passage(_) => self.t(
                "Write or revise this passage",
                "Abschnitt bearbeiten",
                "Locum scrībe",
            ),
            Review(_) => self.t("Set passage status", "Status festlegen", "Statum ēlige"),
            SaveNext => self.t(
                "Save and edit the next passage",
                "Speichern und weiter",
                "Servā et perge",
            ),
            Issues => self.t(
                "Inspect package errors",
                "Paketfehler anzeigen",
                "Errōrēs ostende",
            ),
            Chapter(_) => self.t("Select chapter", "Kapitel wählen", "Caput ēlige"),
            Read(true) => self.t(
                "Open a separate reader",
                "Neue Ansicht öffnen",
                "Aliam fenestram aperī",
            ),
            Read(false) => self.t("Open or resume reading", "Öffnen oder weiterlesen", "Lege"),
            Turn(-1) => self.t("Previous chapter", "Vorheriges Kapitel", "Caput prius"),
            Turn(_) => self.t("Next chapter", "Nächstes Kapitel", "Caput proximum"),
            FindTerm(_) => self.t(
                "Find this term in the grammar",
                "In der Grammatik nachschlagen",
                "In grammaticā quaere",
            ),
            ClearFilter | ClearTopics => {
                self.t("Clear search", "Suche löschen", "Quaestiōnem dēlē")
            }
            SearchCursor(_) => return,
            SubmitSearch => self.t("Search (Enter)", "Suchen (Enter)", "Quaere"),
            Search => self.t("Look up a headword", "Stichwort suchen", "Vocābulum quaere"),
            Annotate => self.t("Annotate the selection", "Auswahl kommentieren", "Adnotā"),
            Note(_) => self.t(
                "Edit annotation",
                "Anmerkung bearbeiten",
                "Adnotātiōnem mūtā",
            ),
            NextNote => self.t("Next annotation", "Nächste Anmerkung", "Adnotātiō proxima"),
            Save => self.t("Save changes", "Änderungen speichern", "Servā"),
            Delete | ConfirmDelete => self.t("Delete this item", "Eintrag löschen", "Dēlē"),
        };
        let width = self.c.width(UiFont, 13., label) + 20.;
        let x = (self.mouse[0] + 10.).min(w - width - 5.).max(5.);
        let y = if self.mouse[1] + 54. > h {
            self.mouse[1] - 38.
        } else {
            self.mouse[1] + 19.
        };
        self.c.fill(Rect(x, y, width, 28.), 2., INK);
        self.c.text(UiFont, 13., x + 10., y + 19., label, PAPER);
    }
}
