// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::packages::{Manuscript, Package, fresh_id};
use Action::*;
use std::fs;

fn draw(d: &mut Desk, c: &mut Canvas) {
    c.begin(d.size.map(|v| v as u32), 1.);
    d.draw(c)
}
fn click(d: &mut Desk, c: &mut Canvas, a: Action) {
    draw(d, c);
    let r = d
        .hits
        .iter()
        .rev()
        .find(|h| h.action == a)
        .unwrap_or_else(|| panic!("missing {a:?}"))
        .rect;
    d.motion([r.0 + r.2 / 2., r.1 + r.3 / 2.]);
    assert_eq!(d.hit().unwrap().action, a);
    d.click();
    d.release()
}
fn catalog() -> Catalog {
    Catalog::scan(&[], &["data/library/gallic-war.losbook".into()])
}
fn desk() -> Desk {
    let size = [860., 610.];
    Desk::new(size, Some(Desk::fresh(size, catalog())))
}
fn release_info(m: &mut Manuscript) {
    m.meta.author = "Author".into();
    m.meta.source = Some("Source".into());
    m.meta.credit = Some("Credit".into());
    m.meta.license = Some("Terms".into());
    m.meta.rights_holder = Some("Holder".into());
    m.meta.distribution = Distribution::Commercial;
}
#[test]
fn translation_workflow_and_linked_scroll() {
    let mut d = desk();
    let mut c = Canvas::new().unwrap();
    for a in [Library, Shelf(0), Translate(0)] {
        click(&mut d, &mut c, a)
    }
    d.editor.as_mut().unwrap().insert("German");
    click(&mut d, &mut c, BookField(Field::Translator));
    d.editor.as_mut().unwrap().insert("My name");
    click(&mut d, &mut c, Save);
    let last = d.session.windows.len() - 1;
    let original = last - 1;
    assert!(d.session.windows[original].linked && d.session.windows[last].linked);
    assert_eq!(d.session.docs[1].paragraphs.len(), 2150);
    click(&mut d, &mut c, Passage(0));
    d.editor.as_mut().unwrap().insert("Erster Absatz.");
    for a in [Review(Stage::Reviewed), SaveNext] {
        click(&mut d, &mut c, a)
    }
    d.editor.as_mut().unwrap().insert("Zweiter Absatz.");
    click(&mut d, &mut c, Save);
    draw(&mut d, &mut c);
    let draft = d.session.docs[1].source.draft().unwrap();
    assert_eq!(draft.rows[0].stage, Stage::Reviewed);
    assert_eq!(draft.rows[1].text, "Zweiter Absatz.");
    assert_eq!(draft.meta.translator.as_deref(), Some("My name"));
    let rect = d.session.windows[original].rect;
    d.motion([rect.0 + 42., rect.1 + 84.]);
    d.scroll(384.);
    draw(&mut d, &mut c);
    let left = d.session.docs[0].row(d.session.position(0));
    assert!(left > 1);
    assert_eq!(d.session.docs[1].row(d.session.position(1)), left);
    click(&mut d, &mut c, Link);
    d.motion([rect.0 + 42., rect.1 + 84.]);
    draw(&mut d, &mut c);
    d.scroll(420.);
    draw(&mut d, &mut c);
    assert_eq!(d.session.docs[1].row(d.session.position(1)), left);
    let data = d.session.save().unwrap();
    let s = Session::load_with(&data, |_| catalog()).unwrap();
    assert_eq!(
        s.docs[1].source.draft().unwrap().rows[1].text,
        "Zweiter Absatz."
    );
    assert!(!s.windows[last].linked);
    assert!(s.docs[0].related(&s.docs[1]));
    let mut d = Desk::new(d.size, Some(s));
    d.browse();
    click(&mut d, &mut c, Parallel(0, 1));
    assert!(d.session.windows.last().unwrap().linked);
}
#[test]
fn release_filters_unwritten_sections_and_validates_rights() {
    let mut d = desk();
    d.author(Some(0), true);
    d.editor.as_mut().unwrap().insert("German");
    d.commit(false);
    d.edit_passage(2);
    d.editor.as_mut().unwrap().insert("Übersetzter Satz.");
    d.commit(false);
    let span = d.session.docs[1].words[0];
    d.session.docs[1].annotate(span, "Private note".into());
    d.author(Some(1), false);
    let f = d.form.as_mut().unwrap();
    assert!(f.book.check_export().is_err());
    release_info(&mut f.book);
    assert!(f.book.check_export().is_err());
    f.book.meta.translator = Some("Translator".into());
    assert_eq!(f.book.check_export().unwrap(), 1);
    assert_eq!(d.form_click(Export), None);
    d.form_click(ConfirmRights);
    assert_eq!(d.form_click(Export), Some(Export));
    let root = std::env::temp_dir().join(fresh_id());
    fs::create_dir(&root).unwrap();
    d.export_book(&root);
    let mut scan = Catalog::scan(std::slice::from_ref(&root), &[]);
    assert!(scan.errors.is_empty());
    let doc = Document::package(scan.books.pop().unwrap());
    assert_eq!(doc.source.text(), "Übersetzter Satz.");
    assert_eq!(doc.source.volume().unwrap().sections, ["1.1.3"]);
    assert_eq!(
        doc.source.package().unwrap().meta.distribution,
        Distribution::Commercial
    );
    assert_eq!(d.session.docs[0].corresponding(0, &doc), None);
    assert_eq!(d.session.docs[0].corresponding(2, &doc), Some(0));
    assert_eq!(doc.corresponding(0, &d.session.docs[0]), Some(2));
    for file in fs::read_dir(root.join(format!("{}.losbook", doc.edition_id()))).unwrap() {
        let bytes = fs::read_to_string(file.unwrap().path()).unwrap();
        assert!(!bytes.contains("Private note") && !bytes.contains("Gallia est omnis"));
    }
    assert!(
        d.session.docs[1]
            .source
            .draft()
            .unwrap()
            .export(&root)
            .is_err()
    );
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn draft_reflow_preserves_notes_and_handles_merged_references() {
    let mut d = desk();
    d.import("Title".into(), "Red.\n\nGreen.\n\nBlue.".into());
    d.author(Some(1), true);
    d.form.as_mut().unwrap().book.meta.study_language = "en".into();
    d.editor.as_mut().unwrap().insert("German");
    d.commit(false);
    d.edit_passage(2);
    d.editor.as_mut().unwrap().insert("Blau.");
    d.commit(false);
    let word = d.session.docs[2].words[0];
    d.session.docs[2].annotate(word, "A color".into());
    d.edit_passage(0);
    d.editor.as_mut().unwrap().insert("Ein längerer Absatz.");
    d.commit(false);
    let doc = &d.session.docs[2];
    assert_eq!(doc.slice(doc.notes[0].span), "Blau");
    d.edit_passage(2);
    d.editor.as_mut().unwrap().insert(" Changed.");
    d.commit(false);
    assert!(d.editor.as_ref().unwrap().invalid);
    d.escape();
    let mut book = d.session.docs[2].source.draft().unwrap().clone();
    book.rows[0].anchors.push("p2".into());
    book.rows.remove(1);
    let target = Document::package(book.render(false).unwrap());
    let src = &d.session.docs[1];
    assert_eq!(src.corresponding(0, &target), Some(0));
    assert_eq!(src.corresponding(1, &target), Some(0));
    assert_eq!(src.corresponding(2, &target), Some(1));
    book.meta.scheme = "different".into();
    assert_eq!(
        src.corresponding(0, &Document::package(book.render(false).unwrap())),
        None
    );
}
#[test]
fn create_dictionary_and_grammar_and_reinstall() {
    let mut d = desk();
    let mut canvas = Canvas::new().unwrap();
    let root = std::env::temp_dir().join(fresh_id());
    fs::create_dir(&root).unwrap();
    for kind in [Resource::Dictionary, Resource::Grammar] {
        for a in [Menu(0), Author(None), BookType(kind)] {
            click(&mut d, &mut canvas, a);
        }
        d.editor.as_mut().unwrap().insert("My reference");
        d.next_field(false);
        d.editor.as_mut().unwrap().insert("Latin");
        let f = d.form.as_mut().unwrap();
        release_info(&mut f.book);
        f.book.meta.explanation_language = Some("en".into());
        if kind == Resource::Dictionary {
            assert!(f.book.import("invalid".into(), true).is_err());
            f.book
                .import("Gallia\tGaul\nGallia\tGaul, region".into(), true)
                .unwrap();
        } else {
            f.book
                .import("1.1.1\tTopic\n1.2.1\tExample".into(), true)
                .unwrap();
        }
        click(&mut d, &mut canvas, Save);
        draw(&mut d, &mut canvas);
        let w = d.session.windows.last().unwrap();
        if kind == Resource::Dictionary {
            assert_eq!(w.kind, Dictionary);
            assert_eq!(w.results().len(), 2);
            assert_eq!(w.results()[0].definition, "Gaul");
        } else {
            assert_eq!(w.kind, Reader);
        }
        let m = d.session.docs[w.doc].source.draft().unwrap();
        let dir = m.export(&root).unwrap();
        let installed = Package::load(&dir).unwrap();
        assert_eq!(installed.meta.kind, kind);
        if kind == Resource::Dictionary {
            assert_eq!(installed.entries.lookup("gallia").len(), 2)
        } else {
            assert_eq!(installed.volume.unwrap().chapters.len(), 2)
        }
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn mcdevitte_covers_the_entire_work_without_inventing_section_numbers() {
    let en = "data/library/gallic-war.mcdevitte.losbook";
    let standalone = Catalog::scan(&[], &[en.into()]);
    assert!(standalone.errors.is_empty(), "{:?}", standalone.errors);
    assert_eq!(standalone.books.len(), 1);
    let english = Document::package(standalone.books.into_iter().next().unwrap());
    let latin = Document::package(catalog().books.into_iter().next().unwrap());
    let v = english.source.volume().unwrap();
    let l = latin.source.volume().unwrap();
    assert_eq!(v.chapters.len(), 404);
    assert_eq!(english.paragraphs.len(), 404);
    assert_eq!(english.address(english.words[0]), "Caes. Gal. 1.1");
    assert_eq!(
        english.address(*english.words.last().unwrap()),
        "Hirt. Gal. 8.55"
    );
    assert_eq!(
        english
            .source
            .package()
            .unwrap()
            .anchors
            .iter()
            .flatten()
            .collect::<Vec<_>>(),
        l.sections.iter().collect::<Vec<_>>()
    );
    for (n, address) in l.sections.iter().enumerate() {
        let chapter = l.chapter_at(latin.paragraphs[n]);
        assert_eq!(latin.corresponding(n, &english), Some(chapter));
        let pos = latin.linked_position(&latin.anchors(n), &english).unwrap();
        let matched = english.linked_anchors(pos);
        assert!(matched.contains(address));
        let reverse = english.linked_position(&matched, &latin).unwrap();
        assert_eq!(latin.linked_anchors(reverse)[0], matched[0]);
        assert!(english.source.text().is_char_boundary(pos));
        assert_eq!(address.rsplit_once('.').unwrap().0, v.sections[chapter]);
    }
    for (n, c) in l.chapters.iter().enumerate() {
        assert_eq!(english.corresponding(n, &latin), Some(latin.row(c.start)));
    }
    for (address, opening) in [
        ("1.1", "All Gaul"),
        ("2.27", "By their arrival"),
        ("6.10", "In the meanwhile"),
        ("7.89", "Vercingetorix, having"),
        ("8.0", "Prevailed on"),
        ("8.46", "Caesar, being informed"),
        ("8.55", "He himself set out"),
    ] {
        let n = v.sections.iter().position(|s| s == address).unwrap();
        assert!(english.source.text()[english.paragraphs[n]..].starts_with(opening));
    }
    assert!(english.source.text().ends_with("recourse to arms."));
    let map = english.alignment().unwrap();
    assert_eq!(map.segments.len(), 2148);
    for (i, prefix) in [
        "All Gaul",
        "All these differ",
        "Of all these",
        "and they are the nearest",
        "One part of these",
        "The Belgae rise",
        "Aquitania extends",
    ]
    .iter()
    .enumerate()
    {
        assert!(english.source.text()[map.segments[i].start..].starts_with(prefix));
    }
    let mut m = Manuscript::from_doc(&english, true);
    m.meta.translation_language = Some("de".into());
    assert_eq!(m.render(true).unwrap().volume.unwrap().sections, v.sections);
    m.rows[0].address = Some("1.1.1".into());
    assert!(m.render(true).is_err());
}

#[test]
fn open_english_from_latin_and_navigate_both_ways() {
    let catalog = Catalog::scan(
        &[],
        &[
            "data/library/gallic-war.losbook".into(),
            "data/library/gallic-war.mcdevitte.losbook".into(),
        ],
    );
    let size = [1280., 820.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, catalog)));
    let mut c = Canvas::new().unwrap();
    for a in [Library, Shelf(0), Chapter(1), Parallel(0, 1)] {
        click(&mut d, &mut c, a)
    }
    draw(&mut d, &mut c);
    let current = |d: &Desk, id: usize| {
        let v = d.session.docs[id].source.volume().unwrap();
        v.chapter_at(d.session.position(id))
    };
    assert_eq!((current(&d, 0), current(&d, 1)), (1, 1));
    d.turn_chapter(1);
    draw(&mut d, &mut c);
    assert_eq!((current(&d, 0), current(&d, 1)), (2, 2));
    let latin = d.session.windows.len() - 2;
    d.raise(latin);
    d.turn_chapter(-1);
    draw(&mut d, &mut c);
    assert_eq!((current(&d, 0), current(&d, 1)), (1, 1));
    let english = d.session.windows.len() - 2;
    let latin = english + 1;
    d.session.windows[english].zoom = 1;
    d.session.windows[english].rect.2 -= 50.;
    draw(&mut d, &mut c);
    let left = &d.session.windows[latin];
    let right = &d.session.windows[english];
    assert_eq!(left.layout.peer, Some(1));
    let line_for = |win: &Window, at: usize| {
        let i = win.layout.items.partition_point(|(s, _, _)| s.start < at);
        win.layout.items[i].1.1
    };
    let mut row = 0;
    for seg in &d.session.docs[1].alignment().unwrap().segments {
        let center = line_for(left, d.session.docs[0].paragraphs[row]);
        assert!((center - line_for(right, seg.start)).abs() < 0.5);
        row += seg.anchors.len();
    }
    let r = right.rect;
    d.motion([r.0 + 42., r.1 + 100.]);
    d.scroll(170.);
    draw(&mut d, &mut c);
    assert_eq!(
        d.session.windows[english].scroll,
        d.session.windows[latin].scroll
    );
    d.scroll(-170.);
    draw(&mut d, &mut c);
    let offset = d.session.docs[1].paragraphs[1] + 100;
    d.session.windows[english].top = Some(offset);
    d.sync_readers(english + 1, d.session.docs[0].paragraphs[7]);
    assert_eq!(d.session.position(1), offset);
    d.sync_readers(english + 1, d.session.docs[0].paragraphs[8]);
    draw(&mut d, &mut c);
    let pos = d.session.position(1);
    assert!(d.session.docs[1].source.text()[pos..].starts_with("[saying]"));
    let doc = &d.session.docs[1];
    let third = doc.alignment().unwrap().segments[9].start;
    assert!(doc.source.text()[third..].starts_with("To this he"));
    let word = doc
        .words
        .iter()
        .find(|w| w.start == third)
        .copied()
        .unwrap();
    let citation = doc.citation(word);
    assert!(citation.contains("Caes. Gal. 1.2  ·"));
    d.session.docs[1].annotate(word, "Keep me".into());
    click(&mut d, &mut c, AlignSection(third));
    draw(&mut d, &mut c);
    assert_eq!(d.session.position(0), d.session.docs[0].paragraphs[9]);
    assert_eq!(d.session.position(1), third);
    d.jump_to(28);
    draw(&mut d, &mut c);
    let census = d.session.docs[0].row(d.session.position(0));
    let second = d.session.docs[0].paragraphs[census + 1];
    let third = d.session.docs[0].paragraphs[census + 2];
    click(&mut d, &mut c, AlignSection(third));
    draw(&mut d, &mut c);
    assert_eq!(d.session.position(0), second);
    // A jump uses each reader's own typeset coordinates. At different font
    // sizes their aligned rows can round to adjacent f32 values.
    let original = d.session.windows[latin].scroll;
    let translation = d.session.windows[english].scroll;
    assert!(
        (original.next_down()..=original.next_up()).contains(&translation),
        "aligned scroll positions differ: {original} vs {translation}"
    );
    d.raise(english);
    click(&mut d, &mut c, Link);
    draw(&mut d, &mut c);
    assert!(!d.hits.iter().any(|h| matches!(h.action, AlignSection(_))));
    let doc = &d.session.docs[1];
    assert_eq!(doc.citation(doc.notes[0].span), citation);
}

#[test]
fn move_translation_marker_and_undo_after_reopening() {
    let books = || {
        Catalog::scan(
            &[],
            &[
                "data/library/gallic-war.losbook".into(),
                "data/library/gallic-war.mcdevitte.losbook".into(),
            ],
        )
    };
    let size = [1280., 820.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, books())));
    let mut c = Canvas::new().unwrap();
    d.parallel(0, 1);
    draw(&mut d, &mut c);
    let marker = |d: &Desk| d.session.docs[1].alignment().unwrap().segments[1].start;
    let original = marker(&d);
    let doc = &d.session.docs[1];
    let word = |phrase: &str| {
        let pos = doc.source.text().find(phrase).unwrap();
        *doc.words.iter().find(|w| w.start == pos).unwrap()
    };
    let river = word("The river Garonne");
    let bracket = word("our] Province");
    let all = word("All these differ");
    let next = word("Of all these,");
    let quote = doc.citation(river);
    d.session.docs[1].annotate(river, "Note".into());
    let point = |d: &Desk, a: Action| {
        let r = d.hits.iter().rev().find(|h| h.action == a).unwrap().rect;
        [r.0 + r.2 / 2., r.1 + r.3 / 2.]
    };
    let drag = |d: &mut Desk, c: &mut Canvas, from: usize, to: Span| {
        draw(d, c);
        d.motion(point(d, AlignSection(from)));
        d.click();
        d.motion(point(d, Word(to)));
        draw(d, c);
        assert!(d.moving_marker());
    };
    drag(&mut d, &mut c, original, river);
    assert_eq!(marker(&d), original);
    d.escape();
    d.release();
    assert_eq!(marker(&d), original);
    drag(&mut d, &mut c, original, next);
    d.release();
    assert_eq!(marker(&d), original);
    drag(&mut d, &mut c, original, river);
    d.release();
    draw(&mut d, &mut c);
    assert_eq!(marker(&d), river.start);
    let doc = &d.session.docs[1];
    assert_eq!(doc.linked_anchors(all.start), ["1.1.1"]);
    assert_eq!(doc.linked_anchors(river.start), ["1.1.2"]);
    assert_eq!(
        doc.alignment().unwrap().target(&["1.1.2".into()]),
        Some(river.start)
    );
    let latin = d.session.docs[0].paragraphs[1];
    assert_eq!(
        point(&d, AlignSection(latin))[1],
        point(&d, AlignSection(river.start))[1]
    );
    drag(&mut d, &mut c, river.start, all);
    d.release();
    assert_eq!(marker(&d), original);
    d.undo_section();
    assert_eq!(marker(&d), river.start);
    drag(&mut d, &mut c, next.start, bracket);
    d.release();
    let doc = &d.session.docs[1];
    assert_eq!(
        doc.alignment().unwrap().segments[2].start,
        bracket.start - 1
    );
    let stored = d.session.save().unwrap();
    let s = Session::load_with(&stored, |_| books()).unwrap();
    let mut d = Desk::new(size, Some(s));
    draw(&mut d, &mut c);
    assert_eq!(marker(&d), river.start);
    assert_eq!(
        d.session.docs[1].alignment().unwrap().segments[2].start,
        bracket.start - 1
    );
    click(&mut d, &mut c, Menu(1));
    click(&mut d, &mut c, UndoSection);
    assert_eq!(
        d.session.docs[1].alignment().unwrap().segments[2].start,
        next.start
    );
    d.undo_section();
    assert_eq!(marker(&d), original);
    let doc = &mut d.session.docs[1];
    assert_eq!(doc.citation(doc.notes[0].span), quote);
    assert!(doc.corrections.is_empty());
    assert!(!doc.move_section(0, river.start));
    assert!(!doc.move_section(original, river.start + 1));
    assert!(!doc.move_section(original, usize::MAX));
    assert!(!doc.move_section(original, 0));
}

fn wait_for_catalog(d: &mut Desk, c: &mut Canvas) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(15);
    while d.downloading() {
        assert!(std::time::Instant::now() < until);
        d.poll_download();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(
        d.editor.is_none(),
        "{}",
        d.editor.as_ref().map_or("", |e| e.text.as_str())
    );
    draw(d, c);
}

#[test]
fn install_caesar_on_an_empty_desk_and_reopen_parallel() {
    let dir = tempfile::tempdir().unwrap();
    install_and_reopen(crate::repository::sample(dir.path()), dir.path());
}

#[test]
fn installed_original_links_to_uninstalled_translation() {
    let dir = tempfile::tempdir().unwrap();
    let size = [1280., 820.];
    let start = crate::repository::sample(dir.path());
    let mut d = Desk::new(size, Some(Desk::fresh(size, start)));
    let mut c = Canvas::new().unwrap();
    let releases = &d.session.store.as_ref().unwrap().index.resources;
    let edition = |kind| {
        releases
            .iter()
            .position(|r| r.meta.work == "phi0448.phi001" && r.meta.kind == kind)
            .unwrap()
    };
    let original = edition(Resource::Book);
    let translation = edition(Resource::Translation);
    d.filter_library("Gallico");
    click(&mut d, &mut c, Listing(original));
    draw(&mut d, &mut c);
    assert!(d.hits.iter().any(|h| h.action == Listing(translation)));
    click(&mut d, &mut c, Install(original));
    wait_for_catalog(&mut d, &mut c);
    click(&mut d, &mut c, Shelf(0));
    click(&mut d, &mut c, Listing(translation));
    assert_eq!(
        d.browser().unwrap().current.destination,
        Destination::Discover
    );
    draw(&mut d, &mut c);
    assert!(d.hits.iter().any(|h| h.action == Install(translation)));
    d.navigate(-1);
    assert_eq!(d.browser().unwrap().current.doc, Some(0));
}

#[test]
#[ignore = "downloads both Caesar editions from the live Library"]
fn live_library_installs_and_reopens_offline() {
    let dir = tempfile::tempdir().unwrap();
    let key =
        ed25519_dalek::VerifyingKey::from_bytes(include_bytes!("../../data/catalog.pub")).unwrap();
    let origin = include_str!("../../data/library-origin.txt").trim();
    let store = Store::open(dir.path().into(), origin.into(), key).unwrap();
    let start = store.attach(Catalog::scan(&[], &[]), false);
    assert!(start.store.as_ref().unwrap().index.resources.is_empty());
    install_and_reopen(start, dir.path());
}

fn install_and_reopen(start: Catalog, root: &std::path::Path) {
    let size = [1280., 820.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, start)));
    let mut c = Canvas::new().unwrap();
    wait_for_catalog(&mut d, &mut c);
    assert!(d.session.docs.is_empty());
    assert!(d.session.issues.is_empty(), "{:?}", d.session.issues);
    assert_eq!(
        d.browser().unwrap().current.destination,
        Destination::Discover
    );
    d.filter_library("mcdevitte");
    draw(&mut d, &mut c);
    let page = d.browser().unwrap().current.clone();
    let results = page.results(d.session.store.as_ref().unwrap());
    assert_eq!(results.len(), 1);
    let original = results[0].primary;
    assert_eq!(
        d.session.store.as_ref().unwrap().index.resources[original]
            .meta
            .work,
        "phi0448.phi001"
    );
    let translation = results[0].target;
    assert_eq!(results[0].translations, [translation]);
    assert_ne!(results[0].target, results[0].primary);
    assert!(d.hits.iter().any(|h| h.action == Listing(original)));
    click(&mut d, &mut c, Listing(translation));
    click(&mut d, &mut c, Install(translation));
    wait_for_catalog(&mut d, &mut c);
    assert_eq!(d.session.docs.len(), 1);
    assert_eq!(d.session.docs[0].paragraphs.len(), 404);
    click(&mut d, &mut c, BrowseTab(Destination::Mine));
    click(&mut d, &mut c, Shelf(0));
    click(&mut d, &mut c, BrowseTab(Destination::Discover));
    d.filter_library("Gallico");
    click(&mut d, &mut c, Listing(original));
    click(&mut d, &mut c, Install(original));
    wait_for_catalog(&mut d, &mut c);
    assert_eq!(d.session.docs[1].paragraphs.len(), 2150);
    click(&mut d, &mut c, BrowseTab(Destination::Updates));
    assert!(d.hits.iter().all(|h| !matches!(h.action, Listing(_))));
    click(&mut d, &mut c, BrowseTab(Destination::Mine));
    let rows = Browser::default().rows(&d.session.docs);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].primary, 1);
    assert_eq!(rows[0].translations, [0]);
    click(&mut d, &mut c, Shelf(0));
    assert_eq!(d.browser().unwrap().current.doc, Some(0));
    d.navigate(-1);
    click(&mut d, &mut c, Shelf(1));
    click(&mut d, &mut c, Parallel(1, 0));
    draw(&mut d, &mut c);
    assert_eq!(d.session.windows.last().unwrap().layout.peer, Some(1));
    let saved = d.session.save().unwrap();
    drop(d);
    // The only available inputs on restart are the saved session and installer cache.
    let key =
        ed25519_dalek::VerifyingKey::from_bytes(include_bytes!("../../data/catalog.pub")).unwrap();
    let offline = Store::open(
        root.into(),
        root.join("unavailable").display().to_string(),
        key,
    )
    .unwrap();
    let restored =
        Session::load_with(&saved, |_| offline.attach(Catalog::scan(&[], &[]), false)).unwrap();
    assert_eq!(restored.docs.len(), 2);
    assert!(restored.docs.iter().all(|d| d.source.available()));
    assert!(restored.issues.is_empty());
    let mut reopened = Desk::new(size, Some(restored));
    draw(&mut reopened, &mut c);
    assert_eq!(
        reopened.session.windows.last().unwrap().layout.peer,
        Some(1)
    );
    assert!(!reopened.downloading());
}

#[test]
fn browser_update_preserves_annotations_on_unchanged_text() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("input/sample.losbook");
    fs::create_dir_all(&folder).unwrap();
    let out = dir.path().join("output");
    let key = ed25519_dalek::SigningKey::from_bytes(&[9; 32]);
    let publish = |revision| {
        let mut m = Manuscript::new_book();
        m.meta.id = "sample".into();
        m.meta.work = "sample".into();
        m.meta.scheme = "paragraph".into();
        m.meta.title = "Sample".into();
        m.meta.study_language = "en".into();
        m.meta.version = format!("1.{revision}.0");
        release_info(&mut m);
        m.meta.distribution = Distribution::Community;
        m.rows[0].text = "One passage.".into();
        fs::write(
            folder.join("manifest.json"),
            serde_json::to_vec(&m.meta).unwrap(),
        )
        .unwrap();
        fs::write(
            folder.join("passages.json"),
            serde_json::to_vec(&m.rows).unwrap(),
        )
        .unwrap();
        crate::repository::publish(folder.parent().unwrap(), &out, revision, &key).unwrap();
    };
    publish(1);
    let store = Store::open(
        dir.path().join("private"),
        out.to_string_lossy().into(),
        key.verifying_key(),
    )
    .unwrap();
    let catalog = store.attach(Catalog::scan(&[], &[]), true);
    let mut d = Desk::new([860., 610.], Some(Desk::fresh([860., 610.], catalog)));
    let mut c = Canvas::new().unwrap();
    click(&mut d, &mut c, Listing(0));
    click(&mut d, &mut c, Install(0));
    wait_for_catalog(&mut d, &mut c);
    let word = d.session.docs[0].words[0];
    d.session.docs[0].annotate(word, "Note".into());
    publish(2);
    click(&mut d, &mut c, Refresh);
    wait_for_catalog(&mut d, &mut c);
    click(&mut d, &mut c, BrowseTab(Destination::Updates));
    click(&mut d, &mut c, Listing(0));
    click(&mut d, &mut c, Install(0));
    wait_for_catalog(&mut d, &mut c);
    assert_eq!(
        d.session.docs[0].source.package().unwrap().meta.version,
        "1.2.0"
    );
    assert_eq!(d.session.docs[0].notes[0].text, "Note");
    assert_eq!(d.session.docs[0].notes.len(), 1);
}

#[test]
fn language_resources_and_study_desk() {
    let dir = tempfile::tempdir().unwrap();
    study_desk(crate::repository::sample(dir.path()), dir.path());
}

#[test]
#[ignore = "installs the live reference packages over HTTPS"]
fn live_language_resources_and_study_desk() {
    let dir = tempfile::tempdir().unwrap();
    let key =
        ed25519_dalek::VerifyingKey::from_bytes(include_bytes!("../../data/catalog.pub")).unwrap();
    let store = Store::open(
        dir.path().into(),
        include_str!("../../data/library-origin.txt").trim().into(),
        key,
    )
    .unwrap();
    study_desk(store.attach(Catalog::scan(&[], &[]), false), dir.path());
}

fn study_desk(start: Catalog, root: &std::path::Path) {
    let size = [1280., 820.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, start)));
    let mut c = Canvas::new().unwrap();
    wait_for_catalog(&mut d, &mut c);
    let resources = &d.session.store.as_ref().unwrap().index.resources;
    let find = |id: &str| resources.iter().position(|r| r.meta.id == id).unwrap();
    let (book, words, grammar) = (
        find("phi0448.phi001.perseus-lat2.83130076"),
        find("whitaker.words.la.en"),
        find("bennett.latin.1918"),
    );
    let grammars = resources
        .iter()
        .enumerate()
        .filter_map(|(i, r)| (r.meta.kind == Resource::Grammar).then_some(i))
        .collect::<Vec<_>>();
    let dictionaries = resources
        .iter()
        .enumerate()
        .filter_map(|(i, r)| {
            (r.meta.kind == Resource::Dictionary && r.meta.subject() == "la").then_some(i)
        })
        .collect::<Vec<_>>();
    let verify_list = |d: &mut Desk, c: &mut Canvas, expected: &[usize]| {
        let mut items = vec![];
        let mut scroll = 0.;
        loop {
            d.browser().unwrap().current.scroll = scroll;
            draw(d, c);
            items.extend(d.hits.iter().filter_map(|h| match h.action {
                Listing(i) | Shelf(i) => Some(i),
                _ => None,
            }));
            let limit = d.session.windows.last().unwrap().limit;
            if scroll >= limit {
                break;
            }
            scroll = (scroll + 180.).min(limit);
        }
        d.browser().unwrap().current.scroll = 0.;
        items.sort_unstable();
        items.dedup();
        assert_eq!(items, expected);
    };
    let books = d
        .session
        .store
        .as_ref()
        .unwrap()
        .index
        .resources
        .iter()
        .enumerate()
        .filter_map(|(i, r)| {
            matches!(r.meta.kind, Resource::Book | Resource::Translation).then_some(i)
        })
        .collect::<Vec<_>>();
    verify_list(&mut d, &mut c, &books);
    click(&mut d, &mut c, Category(Resource::Grammar));
    verify_list(&mut d, &mut c, &grammars);
    d.filter_library("missing");
    verify_list(&mut d, &mut c, &[]);
    click(&mut d, &mut c, ClearFilter);
    verify_list(&mut d, &mut c, &grammars);
    click(&mut d, &mut c, Category(Resource::Dictionary));
    let lang = d
        .session
        .languages(false)
        .iter()
        .position(|l| l == "la")
        .unwrap();
    click(&mut d, &mut c, Menu(6));
    click(&mut d, &mut c, Language(lang));
    verify_list(&mut d, &mut c, &dictionaries);
    click(&mut d, &mut c, Category(Resource::Book));
    d.filter_library("Gallico");
    click(&mut d, &mut c, Listing(book));
    for n in [words, grammar] {
        click(&mut d, &mut c, Listing(n));
        click(&mut d, &mut c, Install(n));
        wait_for_catalog(&mut d, &mut c);
        d.navigate(-1);
    }
    click(&mut d, &mut c, Install(book));
    wait_for_catalog(&mut d, &mut c);
    let id = d
        .session
        .docs
        .iter()
        .position(|d| d.title == "De bello Gallico")
        .unwrap();
    click(&mut d, &mut c, BrowseTab(Destination::Mine));
    verify_list(&mut d, &mut c, &[id]);
    for kind in [Resource::Dictionary, Resource::Grammar] {
        let i = d
            .session
            .docs
            .iter()
            .position(|doc| doc.source.package().unwrap().meta.kind == kind)
            .unwrap();
        click(&mut d, &mut c, Category(kind));
        verify_list(&mut d, &mut c, &[i]);
        click(&mut d, &mut c, BrowseTab(Destination::Discover));
        assert_eq!(d.browser().unwrap().current.section(), kind);
        click(&mut d, &mut c, BrowseTab(Destination::Mine));
        verify_list(&mut d, &mut c, &[i]);
    }
    click(&mut d, &mut c, Close);
    click(&mut d, &mut c, Library);
    assert_eq!(
        d.browser().unwrap().current.destination,
        Destination::Discover
    );
    verify_list(&mut d, &mut c, &books);
    click(&mut d, &mut c, BrowseTab(Destination::Mine));
    click(&mut d, &mut c, Shelf(id));
    click(&mut d, &mut c, Study(id));
    draw(&mut d, &mut c);
    let dict = d
        .session
        .windows
        .iter()
        .find(|w| w.kind == Dictionary)
        .unwrap();
    assert_eq!(dict.query(), "Gallia");
    assert!(!dict.results().is_empty());
    let g = d.session.windows.last().unwrap();
    assert_eq!(g.kind, Grammar);
    assert_eq!(g.topics(&d.session.docs).len(), 383);
    click(&mut d, &mut c, TopicSearch);
    d.editor.as_mut().unwrap().insert("222A");
    click(&mut d, &mut c, SubmitSearch);
    assert!(d.editor.is_none());
    let g = d.session.windows.last().unwrap();
    assert_eq!(g.topics(&d.session.docs)[g.topic.unwrap()].label, "§ 222A");
    click(&mut d, &mut c, TopicSearch);
    d.editor.as_mut().unwrap().insert("ablative absolute");
    d.commit(false);
    draw(&mut d, &mut c);
    assert!(d.menu.is_none() && d.editor.is_none());
    let g = d.session.windows.last().unwrap();
    let first = g.topic_hits.as_ref().unwrap()[0].index;
    assert_eq!(g.topics(&d.session.docs)[first].label, "§ 227");
    click(&mut d, &mut c, Guide(Some(first)));
    click(&mut d, &mut c, Guide(None));
    click(&mut d, &mut c, Search);
    d.editor.as_mut().unwrap().insert("amabat");
    d.commit(false);
    click(&mut d, &mut c, FindTerm("imperfect"));
    draw(&mut d, &mut c);
    let g = d.session.windows.last().unwrap();
    let tense = g.topic_hits.as_ref().unwrap()[0].index;
    assert_eq!(g.topics(&d.session.docs)[tense].label, "§ 260");
    click(&mut d, &mut c, Guide(Some(tense)));
    click(&mut d, &mut c, Guide(None));
    assert_eq!(d.session.windows.last().unwrap().query(), "amabat");
    click(&mut d, &mut c, Search);
    d.editor.as_mut().unwrap().insert("amat");
    d.commit(false);
    draw(&mut d, &mut c);
    let cell = d
        .hits
        .iter()
        .find(|h| matches!(h.action, FormCell(_, 1, 0)))
        .unwrap()
        .action;
    click(&mut d, &mut c, cell);
    assert_eq!(d.session.windows.last().unwrap().query(), "amo");
    let saved = d.session.save().unwrap();
    drop(d);
    let key =
        ed25519_dalek::VerifyingKey::from_bytes(include_bytes!("../../data/catalog.pub")).unwrap();
    let offline = Store::open(
        root.into(),
        root.join("unavailable").display().to_string(),
        key,
    )
    .unwrap();
    let session =
        Session::load_with(&saved, |_| offline.attach(Catalog::scan(&[], &[]), false)).unwrap();
    let mut restored = Desk::new(size, Some(session));
    draw(&mut restored, &mut c);
    assert!(!restored.downloading());
    let w = restored.session.windows.last().unwrap();
    assert_eq!(w.query(), "amo");
    assert!(w.results().iter().any(|m| !m.verbs.is_empty()));
    assert_eq!(w.topics(&restored.session.docs).len(), 383);
}

#[test]
fn switching_dictionary_keeps_the_other_window_independent() {
    let size = [1280., 820.];
    let mut start = catalog();
    let words = Package::load(std::path::Path::new("data/library/whitaker.losbook")).unwrap();
    let mut meta = words.meta.clone();
    meta.id = "test.terms".into();
    meta.title = "Class vocabulary".into();
    meta.format = crate::packages::Format::Entries;
    let other = Package::parse(meta, "Gallia\tClass definition".into()).unwrap();
    start.books.extend([words, other]);
    let mut d = Desk::new(size, Some(Desk::fresh(size, start)));
    let mut c = Canvas::new().unwrap();
    let i = d
        .session
        .windows
        .iter()
        .position(|w| w.kind == Dictionary)
        .unwrap();
    d.raise(i);
    let r = d.session.windows.last().unwrap().rect;
    d.motion([r.0 + 50., r.1 + 20.]);
    click(&mut d, &mut c, Duplicate);
    click(&mut d, &mut c, Menu(7));
    click(&mut d, &mut c, PickResource(2));
    draw(&mut d, &mut c);
    let refs = d
        .session
        .windows
        .iter()
        .filter(|w| w.kind == Dictionary)
        .collect::<Vec<_>>();
    assert_eq!(refs.len(), 2);
    assert_eq!(refs[0].resource, Some(1));
    assert_eq!(refs[1].resource, Some(2));
    assert_eq!(refs[0].query(), refs[1].query());
    assert!(refs[0].results()[0].definition.contains("Gaul"));
    assert_eq!(refs[1].results()[0].definition, "Class definition");
    d.step(1);
    assert!(
        d.session
            .windows
            .iter()
            .filter(|w| w.kind == Dictionary)
            .all(|w| w.query() == d.selected_text())
    );
}

#[test]
fn inline_lookup_keeps_desk_interactive_and_cancels_without_changing_history() {
    let size = [1280., 820.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, catalog())));
    let mut c = Canvas::new().unwrap();
    let original = d.session.windows.last().unwrap().history.clone();
    click(&mut d, &mut c, Search);
    let e = d.editor.as_mut().unwrap();
    assert!(e.selected_all);
    e.insert("a\u{304}mo");
    draw(&mut d, &mut c);
    assert!(d.hits.iter().any(|h| matches!(h.action, Word(_))));
    assert!(
        !d.hits
            .iter()
            .any(|h| matches!(h.action, Save | Cancel | SearchCursor(1)))
    );
    click(&mut d, &mut c, SearchCursor(3));
    d.editor.as_mut().unwrap().backspace();
    assert_eq!(d.editor.as_ref().unwrap().text, "mo");
    d.escape();
    assert_eq!(d.session.windows.last().unwrap().history, original);
    click(&mut d, &mut c, Search);
    d.editor.as_mut().unwrap().insert("abandoned");
    click(&mut d, &mut c, Library);
    assert!(d.browsing());
    assert_eq!(
        d.session
            .windows
            .iter()
            .find(|w| w.kind == Dictionary)
            .unwrap()
            .history,
        original
    );
}

#[test]
fn desk_menus_separate_reference_tools_annotations_notes_and_language() {
    let mut d = desk();
    let mut c = Canvas::new().unwrap();
    let selected = d.selected_text().to_owned();
    let has = |d: &Desk, a| d.hits.iter().any(|h| h.action == a);
    for lang in [1, 2, 0] {
        draw(&mut d, &mut c);
        assert!(!d.hits.iter().any(|h| matches!(h.action, Locale(_))));
        let bar = |action| d.hits.iter().find(|h| h.action == action).unwrap().rect;
        let appearance = bar(Menu(3));
        let library = bar(Library);
        assert!(library.0 > appearance.0 + appearance.2 && library.0 + library.2 <= d.size[0]);
        click(&mut d, &mut c, Menu(3));
        draw(&mut d, &mut c);
        assert!(has(&d, Appearance(crate::Skin::Scholar)));
        assert_eq!(d.menu_limit, 0.);
        click(&mut d, &mut c, Locale(lang));
        assert_eq!(d.session.lang, lang);
        assert_eq!(d.selected_text(), selected);
    }
    click(&mut d, &mut c, Menu(1));
    draw(&mut d, &mut c);
    assert!(has(&d, Open(Dictionary)) && has(&d, Open(Grammar)));
    assert!(has(&d, CopyReference) && !has(&d, NewSlip));
    click(&mut d, &mut c, Menu(4));
    draw(&mut d, &mut c);
    assert!(has(&d, NewSlip) && has(&d, QuoteSlip));
    assert!(!has(&d, NextNote));
    let row = |a| d.hits.iter().find(|h| h.action == a).unwrap().rect;
    assert!(row(NewSlip).1 - row(Annotate).1 > 62.);
    click(&mut d, &mut c, Annotate);
    d.editor.as_mut().unwrap().insert("Place name");
    d.commit(false);
    click(&mut d, &mut c, Menu(4));
    click(&mut d, &mut c, NextNote);
    assert_eq!(d.editor.as_ref().unwrap().text, "Place name");
    d.escape();
    click(&mut d, &mut c, Menu(4));
    click(&mut d, &mut c, QuoteSlip);
    assert!(d.session.slips[0].page.quotes[0].text.contains(&selected));
    assert_eq!(d.session.docs[0].notes.len(), 1);
}

#[test]
fn window_menu_scrolls_past_divider_to_oldest_window() {
    let mut d = desk();
    let mut c = Canvas::new().unwrap();
    for _ in 0..21 {
        d.open(Dictionary, 0, None);
    }
    click(&mut d, &mut c, Menu(2));
    draw(&mut d, &mut c);
    assert!(d.menu_limit > 0.);
    assert!(!d.hits.iter().any(|h| h.action == Bring(0)));
    d.scroll(10000.);
    click(&mut d, &mut c, Bring(0));
    assert_eq!(d.session.windows.last().unwrap().kind, Reader);
}

#[test]
fn title_bar_creates_independent_dictionary_guide_and_conjugation_notes() {
    let size = [1280., 820.];
    let paths = ["gallic-war", "whitaker", "bennett"]
        .map(|name| format!("data/library/{name}.losbook").into());
    let books = || Catalog::scan(&[], &paths);
    let mut d = Desk::new(size, Some(Desk::fresh(size, books())));
    let mut c = Canvas::new().unwrap();
    let capture = |d: &mut Desk, c: &mut Canvas, kind| {
        let r = d
            .session
            .windows
            .iter()
            .find(|w| w.kind == kind)
            .unwrap()
            .rect;
        d.motion([r.0 + 80., r.1 + 18.]);
        draw(d, c);
        let controls = [Zoom(-1), Zoom(1), Extract(0, None), Duplicate, Close].map(|a| {
            d.hits
                .iter()
                .find(|h| h.action == a && h.rect.1 >= r.1 && h.rect.1 < r.1 + 37.)
                .unwrap()
                .rect
        });
        assert!(
            controls
                .windows(2)
                .all(|pair| pair[0].0 + pair[0].2 <= pair[1].0)
        );
        let n = d.session.slips.len();
        click(d, c, Extract(0, None));
        assert_eq!(d.session.slips.len(), n + 1);
        assert!(d.editor.is_none() && d.menu.is_none());
    };
    capture(&mut d, &mut c, Dictionary);
    assert!(d.session.slips[0].page.text.contains("Gaul"));
    click(&mut d, &mut c, TopicSearch);
    d.editor.as_mut().unwrap().insert("227");
    d.commit(false);
    capture(&mut d, &mut c, Grammar);
    assert!(d.session.slips[1].page.text.contains("§ 227"));
    assert!(d.session.slips[1].page.text.contains("Ablative Absolute"));
    click(&mut d, &mut c, Guide(None));
    click(&mut d, &mut c, Search);
    d.editor.as_mut().unwrap().insert("amabat");
    d.commit(false);
    capture(&mut d, &mut c, Grammar);
    let note = &d.session.slips[2];
    assert!(note.page.text.contains("imperfect"));
    assert_eq!(note.table.as_ref().unwrap()[4], "amabat");
    d.step(1);
    assert!(
        d.session
            .windows
            .iter()
            .filter(|w| matches!(w.kind, Dictionary | Grammar))
            .all(|w| w.query() == "est")
    );
    let saved = d.session.save().unwrap();
    let restored = Session::load_with(&saved, |_| books()).unwrap();
    assert_eq!(restored.slips[0].query, "Gallia");
    assert!(restored.slips[1].page.text.contains("§ 227"));
    assert_eq!(restored.slips[2].query, "amabat");
    assert_eq!(restored.slips[2].table.as_ref().unwrap()[4], "amabat");
}

#[test]
fn paperclip_drags_the_note_and_close_only_appears_on_hover() {
    let mut d = desk();
    let mut c = Canvas::new().unwrap();
    d.add_slip(Slip::new("Keep the definition".into()));
    d.motion([0., 0.]);
    draw(&mut d, &mut c);
    assert!(!d.hits.iter().any(|h| h.action == CloseSlip(0)));
    let note = &d.session.slips[0];
    let start = note.rect;
    let clip = note.clip_rect();
    d.motion([clip.0 + 14., clip.1 + 4.]);
    draw(&mut d, &mut c);
    assert_eq!(d.hit().unwrap().action, MoveSlip(0));
    d.click();
    d.motion([clip.0 + 54., clip.1 - 36.]);
    d.release();
    assert_eq!(d.session.slips[0].rect.0, start.0 + 40.);
    assert_eq!(d.session.slips[0].rect.1, start.1 - 40.);
    click(&mut d, &mut c, CloseSlip(0));
    assert_eq!(d.confirm_slip, Some(0));
    assert!(d.editor.is_none());
    click(&mut d, &mut c, RemoveSlip(0));
    assert!(d.session.slips.is_empty());
    assert!(d.reader().is_some());
}

fn drag_note(d: &mut Desk, c: &mut Canvas, action: Action, dx: f32, dy: f32) {
    draw(d, c);
    let r = d.hits.iter().find(|h| h.action == action).unwrap().rect;
    let (x, y) = (r.0 + r.2 * 0.5, r.1 + r.3 * 0.5);
    d.motion([x, y]);
    draw(d, c);
    assert_eq!(d.hit().unwrap().action, action);
    d.click();
    d.motion([x + dx, y + dy]);
    d.release();
    draw(d, c);
}

#[test]
fn resize_note_reflows_and_saves_without_moving_other_notes() {
    let mut d = desk();
    let mut c = Canvas::new().unwrap();
    let text =
        "Ablative Absolute\n".to_owned() + &"Gallia est omnis divisa in partes tres. ".repeat(9);
    d.add_slip(Slip::new(text.clone()));
    d.add_slip(Slip::new("Second".into()));
    draw(&mut d, &mut c);
    let rect = d.session.slips[0].rect;
    let limit = d.session.slips[0].limit;
    assert!(limit > 0.);
    d.motion([rect.0 + 60., rect.1 + 45.]);
    d.scroll(10000.);
    assert_eq!(d.session.slips[0].scroll, limit);
    drag_note(&mut d, &mut c, ResizeSlip(0), 240., 0.);
    let n = &d.session.slips[1];
    assert_eq!(n.page.text, text);
    assert_eq!(n.rect.2, rect.2 + 240.);
    assert!(n.limit < limit && n.scroll == n.limit);
    drag_note(&mut d, &mut c, ResizeSlipTop(1), 0., -300.);
    let n = &d.session.slips[1];
    assert_eq!(n.rect.1, rect.1 - 300.);
    assert_eq!(n.rect.3, rect.3 + 300.);
    assert_eq!(n.scroll, 0.);
    assert_eq!(n.limit, 0.);
    assert_eq!(d.session.slips[0].rect.2, rect.2);
    let restored = Session::load_with(&d.session.save().unwrap(), |_| catalog()).unwrap();
    let saved = &restored.slips[1];
    assert_eq!(saved.rect.2, n.rect.2);
    assert_eq!(saved.rect.3, n.rect.3);
    drag_note(&mut d, &mut c, ResizeSlip(1), 5000., 5000.);
    let r = d.session.slips[1].rect;
    assert_eq!(r.0 + r.2, d.size[0] - 8.);
    assert_eq!(r.1 + r.3, d.size[1] - 8.);
    d.resize([640., 420.]);
    let r = d.session.slips[1].rect;
    assert!(r.0 + r.2 <= 632. && r.1 + r.3 <= 412.);
}

#[test]
fn resizing_forms_preserves_every_row() {
    let mut d = desk();
    let mut c = Canvas::new().unwrap();
    let mut note = Slip::new("Gallia".into());
    note.table = Some(vec!["Gallia".into(); 12]);
    d.add_slip(note);
    drag_note(&mut d, &mut c, ResizeSlip(0), -500., -500.);
    let r = d.session.slips[0].rect;
    assert!(r.2 >= 248. && r.3 >= 171. + Slip::HEADER);
    assert_eq!(d.session.slips[0].limit, 0.);
    drag_note(&mut d, &mut c, ResizeSlipTop(0), 0., -5000.);
    assert_eq!(d.session.slips[0].rect.1, 45.);
}

fn select_words(d: &mut Desk, c: &mut Canvas, kind: Kind, first: usize, last: usize) -> [f32; 2] {
    draw(d, c);
    let index = d
        .session
        .windows
        .iter()
        .rposition(|w| w.kind == kind)
        .unwrap();
    let words: Vec<_> = d
        .hits
        .iter()
        .filter(|h| h.window == Some(index) && matches!(h.action, Word(_) | ReferenceWord(0, _)))
        .map(|h| [h.rect.0 + h.rect.2 / 2., h.rect.1 + h.rect.3 / 2.])
        .collect();
    d.motion(words[first]);
    draw(d, c);
    assert!(matches!(
        d.hit().unwrap().action,
        Word(_) | ReferenceWord(..) | FormCell(..) | FindTerm(..)
    ));
    d.click();
    draw(d, c);
    d.motion(words[last]);
    d.release();
    words[first]
}

fn start_drag(d: &mut Desk, c: &mut Canvas, kind: Kind, first: usize, last: usize) {
    let origin = select_words(d, c, kind, first, last);
    draw(d, c);
    d.motion(origin);
    d.click();
    draw(d, c);
}

fn drop_words(d: &mut Desk, c: &mut Canvas, kind: Kind, first: usize, last: usize) {
    start_drag(d, c, kind, first, last);
    if let Some(note) = d.session.slips.last() {
        let target = note.rect;
        d.motion([target.0 + 48., target.1 + target.3 - 22.]);
        assert!(d.drop_slip().is_some() && d.drop_notebook().is_none());
        draw(d, c);
        d.release();
        assert!(d.active_slip.is_some() && d.writing());
        return;
    }
    let target = d
        .session
        .windows
        .iter()
        .rev()
        .find(|w| w.kind == Notebook)
        .unwrap()
        .rect;
    d.motion([target.0 + 48., target.1 + target.3 - 40.]);
    assert!(d.drop_notebook().is_some());
    draw(d, c);
    d.release();
    assert_eq!(d.session.windows.last().unwrap().kind, Notebook);
}

pub(crate) fn sticky_preview(d: &mut Desk, c: &mut Canvas) {
    click(d, c, Menu(4));
    click(d, c, NewSlip);
    assert!(d.editor.is_none() && d.writing());
    d.session.slips[0].rect = Rect(318., 492., 360., 213.);
    d.write_page("Why does Caesar put omnis here?");
    drop_words(d, c, Reader, 0, 6);
    d.write_page("Compare “all Gaul” with “Gaul as a whole”.");
    d.motion([510., 506.]);
    draw(d, c);
}

#[test]
fn sticky_body_selects_and_edits_without_moving_the_paper() {
    let mut d = desk();
    let mut c = Canvas::new().unwrap();
    click(&mut d, &mut c, Menu(4));
    click(&mut d, &mut c, NewSlip);
    d.write_page("Gallia est");
    d.escape();
    draw(&mut d, &mut c);
    let note = &d.session.slips[0];
    let rect = note.rect;
    let row = &note.view.rows[0];
    let start = [row.stops[0].1, row.y];
    let end = [row.stops[6].1, row.y];
    d.motion(start);
    d.click();
    d.motion(end);
    d.release();
    assert_eq!(d.copy_page().unwrap().plain, "Gallia");
    d.write_page("Rōma");
    assert_eq!(d.session.slips[0].page.text, "Rōma est");
    let after = d.session.slips[0].rect;
    assert_eq!((after.0, after.1), (rect.0, rect.1));
    d.page_key(WritingKey::Finish, false);
    d.write_page(&"\nGallia".repeat(15));
    draw(&mut d, &mut c);
    let note = &d.session.slips[0];
    assert!(note.scroll > 0.);
    let (row, _) = note.view.caret().unwrap();
    assert!(note.view.rows[row].y < rect.1 + rect.3);
    d.page_key(WritingKey::Start, false);
    draw(&mut d, &mut c);
    assert_eq!(d.session.slips[0].scroll, 0.);
}

#[test]
fn inline_sticky_drag_copy_undo_and_reopen() {
    let size = [1280., 820.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, catalog())));
    let mut c = Canvas::new().unwrap();
    sticky_preview(&mut d, &mut c);
    let passage = "Gallia est omnis divisa in partes tres";
    assert_eq!(d.session.slips[0].page.quotes[0].text, passage);
    assert_eq!(d.selected_text(), passage);
    d.page_key(WritingKey::SelectAll, false);
    let clip = d.copy_page().unwrap();
    assert!(clip.plain.contains(passage) && clip.plain.contains("1.1.1"));
    assert!(!clip.plain.contains(OBJECT));
    d.paste_page("different clipboard\nsecond line", Some(&clip));
    assert!(d.session.slips[0].page.quotes.is_empty());
    assert_eq!(
        d.session.slips[0].page.text,
        "different clipboard\nsecond line"
    );
    d.page_key(WritingKey::Undo, false);
    assert_eq!(d.session.slips[0].page.quotes.len(), 1);
    click(&mut d, &mut c, Menu(4));
    click(&mut d, &mut c, Open(Notebook));
    d.paste_page(&clip.plain, Some(&clip));
    let chapter = &d.session.notebooks[0].chapters[0];
    assert_eq!(chapter.text, d.session.slips[0].page.text);
    assert_eq!(chapter.quotes[0].text, passage);
    d.session.windows.retain(|w| w.kind == Notebook);
    let saved = d.session.save().unwrap();
    let mut d = Desk::new(size, Session::load_with(&saved, |_| catalog()));
    click(&mut d, &mut c, SlipCitation(0, 0));
    assert_eq!(d.selected_text(), passage);
    let citation = d.copy_source(true).unwrap();
    click(&mut d, &mut c, Menu(4));
    click(&mut d, &mut c, NewSlip);
    d.paste_page(&citation.plain, Some(&citation));
    assert_eq!(d.session.slips[1].page.quotes[0].text, passage);
    d.page_key(WritingKey::Undo, false);
    assert!(d.session.slips[1].page.text.is_empty());
    click(&mut d, &mut c, SlipText(1));
    click(&mut d, &mut c, CloseSlip(1));
    assert!(d.confirm_slip.is_none() && d.session.slips.len() == 1);
}

#[test]
fn dragging_a_definition_only_clears_it_on_drop() {
    let size = [1280., 820.];
    let paths = ["gallic-war", "whitaker", "bennett"]
        .map(|name| format!("data/library/{name}.losbook").into());
    let mut d = Desk::new(size, Some(Desk::fresh(size, Catalog::scan(&[], &paths))));
    let mut c = Canvas::new().unwrap();
    drag_preview(&mut d, &mut c);
    let source = |d: &Desk| {
        d.session
            .windows
            .iter()
            .find(|w| w.kind == Dictionary)
            .unwrap()
            .selection
            .range
    };
    let selection = source(&d).unwrap();
    d.motion([12., 45.]);
    d.release();
    assert_eq!(source(&d), Some(selection));
    assert_eq!(d.session.notebooks[0].chapters[1].quotes.len(), 1);

    let origin = d
        .hits
        .iter()
        .find(|h| matches!(h.action, ReferenceWord(0, word) if word.start == selection.1.start))
        .unwrap()
        .rect;
    d.motion([origin.0 + 2., origin.1 + 2.]);
    d.click();
    d.motion([758., 441.]);
    assert!(d.drop_notebook().is_some());
    assert_eq!(source(&d), Some(selection));
    d.release();
    assert!(source(&d).is_none());
    assert_eq!(d.session.notebooks[0].chapters[1].quotes.len(), 2);
}

#[test]
fn sticky_collects_dictionary_and_grammar_excerpts() {
    let size = [1280., 820.];
    let paths = ["gallic-war", "whitaker", "bennett"]
        .map(|name| format!("data/library/{name}.losbook").into());
    let mut d = Desk::new(size, Some(Desk::fresh(size, Catalog::scan(&[], &paths))));
    let mut c = Canvas::new().unwrap();
    click(&mut d, &mut c, Menu(4));
    click(&mut d, &mut c, NewSlip);
    d.session.slips[0].rect = Rect(80., 300., 395., 423.);
    drop_words(&mut d, &mut c, Dictionary, 1, 11);
    assert!(d.session.slips[0].page.quotes[0].text.starts_with("Gaul;"));
    click(&mut d, &mut c, TopicSearch);
    d.editor.as_mut().unwrap().insert("227");
    d.commit(false);
    drop_words(&mut d, &mut c, Grammar, 0, 12);
    assert!(d.session.slips[0].page.quotes[1].label.contains("227"));
    assert!(
        d.session
            .windows
            .iter()
            .all(|w| w.selection.range.is_none())
    );
    for (n, kind) in [Dictionary, Grammar].into_iter().enumerate() {
        click(&mut d, &mut c, SlipCitation(0, n));
        draw(&mut d, &mut c);
        let w = d.session.windows.last().unwrap();
        assert_eq!(w.kind, kind);
        let (index, range) = w.selection.range.unwrap();
        assert_eq!(
            &w.selection.text[index][range.start..range.end],
            d.session.slips[0].page.quotes[n].text
        );
    }
}

fn begin_readings(d: &mut Desk, c: &mut Canvas, r: Rect) {
    click(d, c, Menu(4));
    click(d, c, Open(Notebook));
    click(d, c, Menu(9));
    click(d, c, NameNotebook(false));
    d.editor.as_mut().unwrap().insert("Latin readings");
    d.commit(false);
    click(d, c, Menu(10));
    click(d, c, NameChapter(true));
    d.editor.as_mut().unwrap().insert("Caesar · Book I");
    d.commit(false);

    d.session.windows.last_mut().unwrap().rect = r;
    d.write_page("I keep coming back to the opening sentence. When I read it aloud, the pause I hear comes after omnis.");
    drop_words(d, c, Reader, 0, 6);
    let q = &d.session.notebooks[0].chapters[1].quotes[0];
    assert_eq!(q.text, "Gallia est omnis divisa in partes tres");
    assert!(q.label.contains("1.1.1"));
    d.write_page("My first translation was “All Gaul is divided into three parts.” I want to try “Gaul as a whole” and see what changes.\nWhat did Caesar mean by Gaul here?");
}

pub(crate) fn drag_preview(d: &mut Desk, c: &mut Canvas) {
    d.session.windows.retain(|w| w.kind != Grammar);
    for w in &mut d.session.windows {
        w.rect = match w.kind {
            Reader => Rect(28., 73., 619., 402.),
            Dictionary => Rect(67., 510., 525., 233.),
            _ => unreachable!(),
        };
    }
    let r = Rect(674., 133., 573., 463.);
    begin_readings(d, c, r);
    click(d, c, Menu(4));
    click(d, c, Annotate);
    d.editor.as_mut().unwrap().insert("Try “Gaul as a whole”.");
    d.commit(false);
    start_drag(d, c, Dictionary, 1, 11);
    d.motion([r.0 + 84., r.1 + 308.]);
    assert!(d.drop_notebook().is_some());
    draw(d, c);
}

pub(crate) fn study_preview(d: &mut Desk, c: &mut Canvas) {
    for w in &mut d.session.windows {
        (w.rect, w.zoom) = match w.kind {
            Reader => (Rect(33., 84., 635., 898.), 3),
            Dictionary => (Rect(1380., 102., 504., 263.), 4),
            Grammar => (Rect(1390., 406., 494., 602.), 4),
            _ => unreachable!(),
        };
        w.scroll = 0.;
    }
    select_words(d, c, Reader, 15, 19);
    let clip = d.copy_source(true).unwrap();
    fill_notebook(d, c, Rect(704., 69., 640., 705.));
    d.write_page(
        "How do I decide between “when” and “because” when translating an ablative absolute?",
    );
    click(d, c, Menu(4));
    click(d, c, NewSlip);
    d.write_page("Whose language does nostra refer to?");
    d.paste_page(&clip.plain, Some(&clip));
    d.escape();
    d.motion([265., 269.]);
    draw(d, c);
}

// These are presentation layouts only. Never resize a reader's own Desk.
pub(crate) fn arrange_readme(d: &mut Desk, scene: &str) {
    let s = &mut d.session;
    match scene {
        "news" => {
            s.windows.retain(|w| matches!(w.kind, Reader | News));
            s.windows[0].rect = Rect(35., 70., 605., 698.);
            s.windows[1].rect = Rect(665., 90., 580., 548.);
        }
        "readings" => {
            let notebook = s.windows.iter_mut().find(|w| w.kind == Notebook).unwrap();
            notebook.zoom = 4;
            notebook.scroll = 0.;
            s.slips[0].rect = Rect(712., 843., 336., 151.);
            let dict = s.windows.iter().find(|w| w.kind == Dictionary).unwrap();
            let mut table = Slip::forms(&dict.results()[0], dict.query(), None);
            assert!(table.table.is_some());
            table.rect = Rect(1081., 817., 262., 194.);
            s.slips.push(table);
            d.motion([942., 85.]);
        }
        "sticky" => {
            let reader = s.windows.iter_mut().find(|w| w.kind == Reader).unwrap();
            reader.rect.3 = 462.;
            s.slips[0].rect = Rect(58., 601., 274., 138.);
            s.slips[1].rect = Rect(385., 575., 278., 194.);
            d.motion([0., 0.]);
        }
        "parallel" => s.windows.retain(|w| w.kind == Reader),
        "drag" | "course" | "tables" | "diagram" | "clippings" | "notebook-clippings" | "john"
        | "white" | "account" | "share" => {}
        _ => unreachable!(),
    }

    let rects: Vec<_> = d
        .session
        .windows
        .iter()
        .map(|w| w.rect)
        .chain(d.session.slips.iter().map(|s| s.rect))
        .collect();
    for (i, &a) in rects.iter().enumerate() {
        assert!(
            a.0 >= 0. && a.1 >= 37. && a.0 + a.2 <= d.size[0] && a.1 + a.3 <= d.size[1] - 34.,
            "{scene} has a clipped window {a:?}"
        );
        for &b in &rects[..i] {
            assert!(
                a.0 + a.2 + 12. <= b.0
                    || b.0 + b.2 + 12. <= a.0
                    || a.1 + a.3 + 12. <= b.1
                    || b.1 + b.3 + 12. <= a.1,
                "{scene} has overlapping windows {a:?} and {b:?}"
            );
        }
    }
}

pub(crate) fn notebook_preview(d: &mut Desk, c: &mut Canvas) {
    fill_notebook(d, c, Rect(50., 251., 614., 510.));
}

fn fill_notebook(d: &mut Desk, c: &mut Canvas, r: Rect) {
    begin_readings(d, c, r);
    drop_words(d, c, Dictionary, 1, 11);
    assert!(
        d.session.notebooks[0].chapters[1].quotes[1]
            .text
            .starts_with("Gaul;")
    );
    d.write_page("Look for this construction in the next chapter.");
    click(d, c, TopicSearch);
    d.editor.as_mut().unwrap().insert("227");
    d.commit(false);
    drop_words(d, c, Grammar, 0, 12);
    assert!(
        d.session.notebooks[0].chapters[1].quotes[2]
            .label
            .contains("227")
    );
    d.motion([r.0 + 225., r.1 + 18.]);
    draw(d, c);
}

#[test]
fn notebook_drags_reopen_sources_and_preserve_offline_quotes() {
    let size = [1280., 820.];
    let paths = ["gallic-war", "whitaker", "bennett"]
        .map(|name| format!("data/library/{name}.losbook").into());
    let books = || Catalog::scan(&[], &paths);
    let mut d = Desk::new(size, Some(Desk::fresh(size, books())));
    let mut c = Canvas::new().unwrap();
    notebook_preview(&mut d, &mut c);
    assert!(
        d.session
            .windows
            .iter()
            .all(|w| w.selection.range.is_none())
    );
    assert_eq!(d.selected_text(), "Gallia est omnis divisa in partes tres");
    d.session.windows.retain(|w| w.kind == Notebook);
    let saved = d.session.save().unwrap();
    let mut d = Desk::new(size, Session::load_with(&saved, |_| books()));
    for (n, kind) in [Reader, Dictionary, Grammar].into_iter().enumerate() {
        click(&mut d, &mut c, OpenCitation(1, n));
        draw(&mut d, &mut c);
        let w = d.session.windows.last().unwrap();
        assert_eq!(w.kind, kind);
        if kind == Reader {
            assert_eq!(d.selected_text(), "Gallia est omnis divisa in partes tres");
        } else {
            let (index, range) = w.selection.range.unwrap();
            let q = &d.session.notebooks[0].chapters[1].quotes[n];
            assert_eq!(&w.selection.text[index][range.start..range.end], q.text);
        }
        let r = w.rect;
        d.motion([r.0 + 75., r.1 + 20.]);
        click(&mut d, &mut c, Close);
    }
    let mut offline = Desk::new(
        size,
        Session::load_with(&saved, |_| Catalog::scan(&[], &[])),
    );
    click(&mut offline, &mut c, OpenCitation(1, 0));
    assert!(matches!(
        offline.editor.as_ref().unwrap().purpose,
        Edit::Message
    ));
    assert_eq!(offline.session.notebooks[0].chapters[1].quotes.len(), 3);
}

#[test]
fn notebook_writing_search_and_independent_views() {
    let mut d = desk();
    let mut c = Canvas::new().unwrap();
    click(&mut d, &mut c, Menu(4));
    click(&mut d, &mut c, Open(Notebook));
    d.write_page("Greek\nλόγος");
    assert_eq!(d.session.notebooks[0].chapters[0].text, "Greek\nλόγος");
    click(&mut d, &mut c, Menu(10));
    click(&mut d, &mut c, NameChapter(true));
    d.editor.as_mut().unwrap().insert("Latin");
    d.commit(false);
    click(&mut d, &mut c, SearchNotebook);
    d.editor.as_mut().unwrap().insert("greek");
    d.commit(false);
    draw(&mut d, &mut c);
    assert!(d.hits.iter().any(|h| h.action == ChapterMatch(0, 0)));
    click(&mut d, &mut c, Duplicate);
    click(&mut d, &mut c, Menu(9));
    click(&mut d, &mut c, NameNotebook(true));
    d.editor.as_mut().unwrap().insert("More");
    d.commit(false);
    let mut views = d.session.windows.iter().filter_map(|w| w.notebook.as_ref());
    assert_eq!(views.next().unwrap().filter, "greek");
    assert_eq!(views.next().unwrap().book, 1);
}

#[test]
fn notebook_form_drag_does_not_trigger_lookup_but_click_still_does() {
    let size = [1280., 820.];
    let paths = ["gallic-war", "whitaker", "bennett"]
        .map(|name| format!("data/library/{name}.losbook").into());
    let mut d = Desk::new(size, Some(Desk::fresh(size, Catalog::scan(&[], &paths))));
    let mut c = Canvas::new().unwrap();
    click(&mut d, &mut c, Menu(4));
    click(&mut d, &mut c, Open(Notebook));
    click(&mut d, &mut c, Guide(None));
    draw(&mut d, &mut c);
    let cell = FormCell(0, 0, 1);
    let r = d.hits.iter().find(|h| h.action == cell).unwrap().rect;
    d.motion([r.0 + r.2 / 2., r.1 + r.3 / 2.]);
    assert_eq!(d.hit().unwrap().action, cell);
    d.click();
    d.motion([155., 700.]);
    d.release();
    let q = &d.session.notebooks[0].chapters[0].quotes[0];
    assert_eq!(q.text, "Galliae");
    assert!(q.label.contains("WORDS"));
    click(&mut d, &mut c, cell);
    assert_eq!(d.session.windows.last().unwrap().query(), "Galliae");
    let r = d.session.windows.last().unwrap().rect;
    d.motion([r.0 + 50., r.1 + 20.]);
    click(&mut d, &mut c, Close);
    click(&mut d, &mut c, OpenCitation(0, 0));
    draw(&mut d, &mut c);
    let w = d.session.windows.last().unwrap();
    assert!(w.morphology && w.topic.is_none());
    assert_eq!(w.query(), "Gallia");
    let (i, span) = w.selection.range.unwrap();
    assert_eq!(&w.selection.text[i][span.start..span.end], "Galliae");
}

#[test]
fn notebook_shortcut_works_on_imports_after_reflow() {
    let mut d = desk();
    let mut c = Canvas::new().unwrap();
    d.import("Verse".into(), "Ἐν ἀρχῇ\n\nἦν ὁ λόγος".into());
    let i = d.reader().unwrap();
    let doc = &d.session.docs[d.session.windows[i].doc];
    let span = doc.words[2].through(doc.words[4]);
    d.session.windows[i].span = Some(span);
    click(&mut d, &mut c, Menu(4));
    click(&mut d, &mut c, QuoteInNotebook);
    assert_eq!(
        d.session.notebooks[0].chapters[0].quotes[0].text,
        "ἦν ὁ λόγος"
    );
    d.session.windows[i].zoom = 4;
    d.session.windows[i].span = None;
    d.resize([970., 710.]);
    click(&mut d, &mut c, OpenCitation(0, 0));
    assert_eq!(d.selected_text(), "ἦν ὁ λόγος");
}

#[test]
fn notebook_one_page_keeps_citations_in_place_through_edits_and_undo() {
    use WritingKey::*;
    let mut d = desk();
    let mut c = Canvas::new().unwrap();
    d.import("Verse".into(), "Ἐν ἀρχῇ".into());
    let reader = d.reader().unwrap();
    d.session.windows[reader].span = Some(Span {
        start: 0,
        end: "Ἐν ἀρχῇ".len(),
    });
    click(&mut d, &mut c, Menu(4));
    click(&mut d, &mut c, Open(Notebook));
    d.write_page("BeforeAfter");
    d.page_key(Start, false);
    for _ in 0..6 {
        d.page_key(Right, false);
    }
    d.raise(reader);
    d.quote_in_notebook();
    d.write_page("second ");
    assert_eq!(
        d.session.notebooks[0].chapters[0].text,
        format!("Before{OBJECT}second After")
    );
    d.page_key(Start, false);
    for _ in 0..6 {
        d.page_key(Right, false);
    }
    d.page_key(Delete, false);
    let chapter = &d.session.notebooks[0].chapters[0];
    assert_eq!(chapter.text, "Beforesecond After");
    assert!(chapter.quotes.is_empty());
    d.page_key(Undo, false);
    d.page_key(SelectAll, false);
    assert!(d.page_selection().contains("Ἐν ἀρχῇ"));
    d.write_page("new");
    d.page_key(Undo, false);
    d.page_key(Redo, false);
    assert_eq!(d.session.notebooks[0].chapters[0].text, "new");
    d.page_key(Undo, false);
    let chapter = &d.session.notebooks[0].chapters[0];
    assert_eq!(chapter.text, format!("Before{OBJECT}second After"));
    assert_eq!(chapter.quotes[0].text, "Ἐν ἀρχῇ");
    click(&mut d, &mut c, OpenCitation(0, 0));
    assert_eq!(d.selected_text(), "Ἐν ἀρχῇ");
}

#[test]
fn notebook_long_chapter_reflows_selects_and_restores_the_caret() {
    use WritingKey::*;
    let mut d = desk();
    let mut c = Canvas::new().unwrap();
    d.open(Notebook, 0, None);
    let text = "Long words and short ones. αὐτός\n".repeat(70);
    d.write_page(&text);
    d.write_page("a\u{304}");
    d.page_key(Backspace, false);
    assert_eq!(d.session.notebooks[0].chapters[0].text, text);
    draw(&mut d, &mut c);
    let win = d.session.windows.last().unwrap();
    assert!(win.scroll > 1000.);
    let v = win.notebook.as_ref().unwrap();
    let row = &v.rows[v.rows.len() - 3];
    let start = row.stops[0].0;
    let (end, x) = row.stops[4];
    let y = row.y;
    d.motion([row.stops[0].1, y]);
    assert_eq!(d.hit().unwrap().action, PageText);
    d.click();
    d.motion([x, y]);
    d.release();
    assert_eq!(d.page_selection(), &text[start..end]);
    d.write_page("Revised");
    let expected = format!("{}Revised{}", &text[..start], &text[end..]);
    assert_eq!(d.session.notebooks[0].chapters[0].text, expected);
    let bytes = d.session.save().unwrap();
    let restored = Session::load_with(&bytes, |_| catalog()).unwrap();
    let mut d = Desk::new([1100., 730.], Some(restored));
    d.session.windows.last_mut().unwrap().rect.2 = 540.;
    draw(&mut d, &mut c);
    let v = d.session.windows.last().unwrap().notebook.as_ref().unwrap();
    assert_eq!(v.cursor, start + "Revised".len());
    d.page_key(Up, false);
    d.page_key(Down, false);
    d.write_page("!");
    assert!(d.session.notebooks[0].chapters[0].text.contains("Revised!"));
}

#[test]
fn starter_collection_installs_and_opens_every_reader() {
    let dir = tempfile::tempdir().unwrap();
    let mut catalog = crate::repository::sample(dir.path());
    let indices: Vec<_> = catalog
        .store
        .as_ref()
        .unwrap()
        .index
        .resources
        .iter()
        .enumerate()
        .filter_map(|(i, r)| (r.meta.subject() == "la" && r.meta.matches("starter")).then_some(i))
        .collect();
    assert_eq!(indices.len(), 4);
    for i in indices {
        catalog = catalog.store.unwrap().run(Change::Install(i), &[]).unwrap();
    }
    assert!(catalog.errors.is_empty());
    let size = [1280., 820.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, catalog)));
    let mut c = Canvas::new().unwrap();
    for (work, part, count, start) in [
        ("dooge.latin", 3, 79, "LESSON I"),
        ("ritchie.fabulae", 2, 12, "1. THE ARK"),
        ("lhomond.viri", 2, 30, "I. Romani"),
        ("gellius.stories", 2, 41, "I. VERGIL"),
    ] {
        let i = d
            .session
            .docs
            .iter()
            .position(|doc| doc.source.package().unwrap().meta.work == work)
            .unwrap();
        let doc = &d.session.docs[i];
        let group: Vec<_> = doc
            .source
            .volume()
            .unwrap()
            .chapters
            .iter()
            .filter(|ch| ch.book == part)
            .collect();
        assert_eq!(group.len(), count);
        let pos = group.iter().find(|ch| ch.number == 1).unwrap().start;
        assert!(doc.source.text()[pos..].starts_with(start));
        d.open(Reader, i, None);
        d.session.windows.last_mut().unwrap().jump = Some(pos);
        draw(&mut d, &mut c);
        assert!(
            d.hits
                .iter()
                .any(|h| matches!(h.action, Word(span) if span.start==pos))
        );
    }
}

fn course_catalog() -> Catalog {
    Catalog::scan(&[], &["data/library/dooge.latin.losbook".into()])
}

fn study_lesson_two(d: &mut Desk, c: &mut Canvas) {
    click(d, c, Library);
    click(d, c, Shelf(0));
    click(d, c, Study(0));
    assert_eq!(d.session.name, "Latin for Beginners");
    draw(d, c);
    assert_eq!(d.session.windows.iter().filter(|w| w.no_topic).count(), 1);
    click(d, c, Turn(1));
    draw(d, c);
    assert!(d.session.windows.iter().all(|w| !w.no_topic));
    let doc = &d.session.docs[0];
    let i = doc
        .source
        .volume()
        .unwrap()
        .sections
        .iter()
        .position(|s| s == "3.2.20")
        .unwrap();
    let pos = doc.paragraphs[i];
    d.session.windows.last_mut().unwrap().jump = Some(pos);
    draw(d, c);
    let word = doc_word(d, pos);
    click(d, c, Word(word));
    draw(d, c);
    let dict = d
        .session
        .windows
        .iter()
        .find(|w| w.kind == Dictionary)
        .unwrap();
    assert_eq!(dict.query(), "nauta");
    assert!(dict.results()[0].definition.contains("sailor"));
    assert_eq!(dict.results()[0].origin.unwrap().1, Some((2, pos)));
}

fn doc_word(d: &Desk, pos: usize) -> Span {
    *d.session.docs[0]
        .words
        .iter()
        .find(|w| w.start >= pos)
        .unwrap()
}

pub(crate) fn course_preview(d: &mut Desk, c: &mut Canvas) {
    study_lesson_two(d, c);
    for w in &mut d.session.windows {
        w.zoom = if w.kind == Reader { 1 } else { 3 };
    }
    let i = d
        .session
        .windows
        .iter()
        .position(|w| w.kind == Grammar)
        .unwrap();
    let topic = d.session.windows[i]
        .topics(&d.session.docs)
        .iter()
        .position(|t| t.label == "§24")
        .unwrap();
    d.raise(i);
    let w = d.session.windows.last_mut().unwrap();
    w.topic = Some(topic);
    w.last_topic = topic;
    draw(d, c);
    drop_words(d, c, Grammar, 3, 11);
    d.write_page(
        "Nauta pugnat.    Nautae pugnant.\nBoth endings change when I add a second sailor.",
    );
    d.motion([0., 0.]);
    draw(d, c);
}

#[test]
fn course_tools_and_desk_round_trip() {
    let size = [1920., 1080.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, course_catalog())));
    let mut c = Canvas::new().unwrap();
    course_preview(&mut d, &mut c);
    arrange_readme(&mut d, "course");
    assert_eq!(d.session.windows.len(), 6);
    let saved = d.session.save().unwrap();
    let s = Session::load_with(&saved, |_| course_catalog()).unwrap();
    let mut d = Desk::new(size, Some(s));
    assert_eq!(d.session.notebooks[0].chapters[0].quotes.len(), 1);
    d.name_desk(false, "Latin");
    d.switch_desk(0);
    assert_eq!(d.session.name, "Main");
    assert!(d.session.course.is_none());
    d.study_course(0);
    assert_eq!(d.session.name, "Latin");
    assert_eq!(d.session.parked.len(), 1);
    assert_eq!(d.session.notebooks.len(), 1);
    draw(&mut d, &mut c);
    let dict = d
        .session
        .windows
        .iter()
        .find(|w| w.kind == Dictionary)
        .unwrap();
    let offset = dict.results()[0].origin.unwrap().0;
    click(&mut d, &mut c, CourseSource(offset));
    assert_eq!(d.session.position(0), offset);
    let listed = dict_address(&d);
    click(&mut d, &mut c, CourseSource(listed));
    assert_eq!(d.session.position(0), listed);
    click(&mut d, &mut c, Turn(1));
    draw(&mut d, &mut c);
    assert!(
        d.session
            .windows
            .iter()
            .filter(|w| w.kind == Grammar)
            .all(|w| w.lesson == Some(3))
    );
    assert_eq!(d.session.windows.iter().filter(|w| w.no_topic).count(), 1);
}
fn dict_address(d: &Desk) -> usize {
    d.session
        .windows
        .iter()
        .find(|w| w.kind == Dictionary)
        .unwrap()
        .results()[0]
        .origin
        .unwrap()
        .1
        .unwrap()
        .1
}

#[test]
fn signed_course_installs_all_tools() {
    let dir = tempfile::tempdir().unwrap();
    install_course(crate::repository::sample(dir.path()), dir.path());
}

#[test]
#[ignore = "downloads Latin for Beginners over HTTPS"]
fn live_course_installs_all_tools() {
    let dir = tempfile::tempdir().unwrap();
    let key =
        ed25519_dalek::VerifyingKey::from_bytes(include_bytes!("../../data/catalog.pub")).unwrap();
    let store = Store::open(
        dir.path().into(),
        include_str!("../../data/library-origin.txt").trim().into(),
        key,
    )
    .unwrap();
    install_course(store.attach(Catalog::scan(&[], &[]), false), dir.path());
}

fn install_course(catalog: Catalog, root: &std::path::Path) {
    let size = [1280., 820.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, catalog)));
    let mut c = Canvas::new().unwrap();
    wait_for_catalog(&mut d, &mut c);
    d.filter_library("D’Ooge");
    let i = d
        .session
        .store
        .as_ref()
        .unwrap()
        .index
        .resources
        .iter()
        .position(|r| r.meta.work == "dooge.latin")
        .unwrap();
    click(&mut d, &mut c, Listing(i));
    click(&mut d, &mut c, Install(i));
    wait_for_catalog(&mut d, &mut c);
    assert_eq!(d.session.docs.len(), 7);
    let book = d.session.docs[0].source.package().unwrap();
    assert!(book.styles.is_some());
    assert!(!book.visible(0..book.text.len()).contains(['«', '»']));
    click(&mut d, &mut c, Study(0));
    arrange_readme(&mut d, "course");
    let source = |role| {
        d.session
            .docs
            .iter()
            .position(|doc| {
                doc.source
                    .package()
                    .unwrap()
                    .component
                    .as_ref()
                    .is_some_and(|c| c.role == role)
            })
            .unwrap()
    };
    use crate::publication::Role;
    let reverse = source(Role::Reverse);
    let dict = source(Role::Dictionary);
    let vocab = source(Role::Vocabulary);
    assert_eq!(
        d.session.docs[source(Role::Exercises)]
            .source
            .package()
            .unwrap()
            .topics
            .len(),
        79
    );
    click(&mut d, &mut c, Turn(1));
    click(&mut d, &mut c, Menu(1));
    click(&mut d, &mut c, CourseTool(vocab));
    draw(&mut d, &mut c);
    let pane = d.session.windows.last().unwrap();
    assert!(
        pane.topics(&d.session.docs)[pane.topic.unwrap()]
            .body
            .contains("nauta")
    );
    click(&mut d, &mut c, Menu(5));
    click(&mut d, &mut c, SwitchDesk(0));
    assert!(d.session.course.is_none());
    d.import("Different book".into(), "Nautae pugnant.".into());
    d.open(Dictionary, 0, None);
    let w = d.session.windows.last_mut().unwrap();
    w.choose(Some(dict));
    w.visit("Nautae");
    draw(&mut d, &mut c);
    let pane = d.session.windows.last().unwrap();
    assert!(pane.results()[0].definition.contains("sailor"));
    click(&mut d, &mut c, Menu(7));
    click(&mut d, &mut c, PickResource(reverse));
    d.session.windows.last_mut().unwrap().visit("sailor");
    draw(&mut d, &mut c);
    assert!(
        d.session.windows.last().unwrap().results()[0]
            .definition
            .starts_with("nauta")
    );
    let saved = d.session.save().unwrap();
    let key =
        ed25519_dalek::VerifyingKey::from_bytes(include_bytes!("../../data/catalog.pub")).unwrap();
    let offline = Store::open(root.into(), "offline".into(), key).unwrap();
    let s = Session::load_with(&saved, |_| offline.attach(Catalog::scan(&[], &[]), false)).unwrap();
    assert!(s.docs.iter().all(|doc| doc.source.available()));
    assert_eq!(s.parked[0].windows.len(), 7);
}

#[test]
fn course_fits_small_desks_and_rejects_broken_indices() {
    for size in [[860., 610.], [1100., 740.], [1160., 672.]] {
        let mut d = Desk::new(size, Some(Desk::fresh(size, course_catalog())));
        d.study_course(0);
        arrange_readme(&mut d, "course");
    }
    let files = crate::repository::folder(std::path::Path::new("data/library/dooge.latin.losbook"))
        .unwrap();
    for (path, val) in [
        ("/schema", serde_json::json!(1)),
        ("/desk", serde_json::Value::Null),
        ("/desk/start", serde_json::json!("3.999.1")),
        (
            "/desk/layouts/0/columns/1/rows/0/widget",
            serde_json::json!("reader"),
        ),
        ("/desk/layouts/3/min_width", serde_json::json!(900)),
        ("/word_joiners", serde_json::json!("a")),
        ("/resources/0/entries/0/span", serde_json::json!([1, 0, 2])),
        (
            "/resources/0/entries/1/listed",
            serde_json::json!("3.100.1"),
        ),
        ("/resources/1/role", serde_json::json!("dictionary")),
        (
            "/resources/2/topics/0/rows",
            serde_json::json!(["3.1.1", "3.2.1"]),
        ),
    ] {
        let mut bad = files.clone();
        let data = bad.get_mut("publication.json").unwrap();
        let mut spec: serde_json::Value = serde_json::from_str(data).unwrap();
        *spec.pointer_mut(path).unwrap() = val;
        *data = spec.to_string();
        assert!(Package::from_files(bad).is_err(), "{path}");
    }
}

#[test]
fn course_tracks_every_lesson_and_printed_word_divisions() {
    use crate::publication::Role;
    let size = [1280., 820.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, course_catalog())));
    d.study_course(0);
    let mut notes = 0;
    for n in 1..=79 {
        d.sync_course();
        let book = &d.session.docs[0];
        let v = book.source.volume().unwrap();
        let mut roles = Vec::new();
        for w in d
            .session
            .windows
            .iter()
            .filter(|w| w.kind == Grammar && !w.no_topic)
        {
            let p = d.session.docs[w.resource.unwrap()]
                .source
                .package()
                .unwrap();
            let c = p.component.as_ref().unwrap();
            let i = w.topic.unwrap();
            let (lesson, at) = c.sections[i];
            assert_eq!(lesson, n);
            let chapter = &v.chapters[v.chapter_at(at)];
            assert_eq!((chapter.book, chapter.number), (3, n));
            let topic = &p.topics[i];
            let first = topic.body.lines().next().unwrap();
            if let Some(table) = book.table_at(at) {
                assert_eq!(table.span.start, at);
                assert_eq!(topic.tables[0].0, 0);
                assert!(std::ptr::eq(table, topic.tables[0].1.as_ref()));
                assert_eq!(first, book.slice(table.span).replace(['\n', '\t'], " "));
            } else {
                assert!(
                    book.slice(Span {
                        start: at,
                        end: book.source.text().len()
                    })
                    .starts_with(first)
                );
            }
            roles.push(c.role);
        }
        assert!(
            roles.contains(&Role::Grammar) && roles.contains(&Role::Exercises),
            "Lesson {n}"
        );
        notes += usize::from(roles.contains(&Role::Commentary));
        d.turn_chapter(1);
    }
    assert_eq!(notes, 61);
    let dict = d
        .session
        .windows
        .iter()
        .find(|w| w.kind == Dictionary)
        .unwrap()
        .resource
        .unwrap();
    let entries = d.session.docs[dict]
        .source
        .package()
        .unwrap()
        .component
        .as_ref()
        .unwrap();
    let book = &d.session.docs[0];
    for (word, meaning) in [
        ("Naut-ae", "sailor"),
        ("agri´cola", "farmer"),
        ("pugna-t", "fight"),
        ("puel´la", "girl"),
    ] {
        assert!(
            book.words.iter().any(|&span| book.slice(span) == word),
            "{word}"
        );
        assert!(
            entries
                .lookup(word)
                .iter()
                .any(|m| m.definition.contains(meaning)),
            "{word}"
        );
    }
}

#[test]
fn course_emphasis_keeps_reader_offsets_and_plain_quotations() {
    let size = [1280., 820.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, course_catalog())));
    d.study_course(0);
    let doc = &d.session.docs[0];
    let raw = doc.source.text();
    let start = raw.find("19.» «Subject").unwrap();
    let latin = raw[start..].find("Latin, like English").unwrap() + start;
    let span = Span {
        start,
        end: latin + 5,
    };
    let style = doc.styles().unwrap();
    let bold_at = |at| style.bold.iter().any(|r| r.contains(&style.offset(at)));
    assert!(bold_at(start));
    assert!(bold_at(raw.find("Subject and Predicate.»").unwrap()));
    assert!(!bold_at(latin));
    assert_eq!(doc.slice(span), "19. Subject and Predicate. 1. Latin");
    assert!(doc.address(span).ends_with("3.1.3"));
    assert!(
        !doc.slice(Span {
            start: 0,
            end: raw.len()
        })
        .contains(['«', '»'])
    );
    for tool in &d.session.docs[1..] {
        assert!(!tool.source.text().contains(['«', '»']));
    }
    let page = d.session.windows.last_mut().unwrap();
    page.span = Some(span);
    assert_eq!(
        d.copy_source(false).unwrap().plain,
        "19. Subject and Predicate. 1. Latin"
    );
    assert!(!d.copy_source(true).unwrap().plain.contains(['«', '»']));
    let q = d.session.reader_quote(d.reader().unwrap()).unwrap();
    d.turn_chapter(1);
    d.follow_citation(&q);
    assert_eq!(d.selected_text(), q.text);
    let g = d
        .session
        .windows
        .iter()
        .find(|w| w.kind == Grammar)
        .unwrap();
    let topic = &g.topics(&d.session.docs)[0];
    assert_eq!(&topic.body[topic.bold[1].clone()], "Subject and Predicate.");
    let other = Document::new("French".into(), "«Bonjour»".into());
    assert_eq!(
        other.slice(Span {
            start: 0,
            end: other.source.text().len()
        }),
        "«Bonjour»"
    );
}

#[test]
fn course_styling_is_selected_only_by_the_package() {
    let mut files =
        crate::repository::folder(std::path::Path::new("data/library/dooge.latin.losbook"))
            .unwrap();
    let styles = files.remove("styles.json").unwrap();
    let literal = Package::from_files(files.clone()).unwrap();
    assert!(literal.styles.is_none());
    assert!(
        literal
            .visible(0..literal.text.len())
            .contains("«Galba est agricola»")
    );
    let grammar = |p: &Package| {
        p.publication
            .as_ref()
            .unwrap()
            .tools
            .iter()
            .find(|t| t.component.as_ref().unwrap().role == crate::publication::Role::Grammar)
            .unwrap()
            .topics[0]
            .body
            .clone()
    };
    assert!(grammar(&literal).contains("«19.»"));
    let mut manifest: serde_json::Value = serde_json::from_str(&files["manifest.json"]).unwrap();
    manifest["id"] = "another.edition".into();
    files.insert("manifest.json".into(), manifest.to_string());
    files.insert("styles.json".into(), styles);
    let renamed = Package::from_files(files).unwrap();
    assert_eq!(renamed.text, literal.text);
    assert!(grammar(&renamed).starts_with("19. Subject and Predicate."));
    let tools = &renamed.publication.as_ref().unwrap().tools;
    let hits = tools[0].component.as_ref().unwrap().lookup("nauta");
    let hit = &hits[0];
    assert_eq!(&hit.head[hit.head_bold[0].clone()], "nauta, -ae");
    assert!(
        hit.bold
            .iter()
            .any(|r| &hit.definition[r.clone()] == "nāvis")
    );
}

#[test]
fn book_style_update_reflows_existing_views_without_moving_annotations() {
    let mut files =
        crate::repository::folder(std::path::Path::new("data/library/dooge.latin.losbook"))
            .unwrap();
    files.remove("styles.json");
    let mut catalog = Catalog::scan(&[], &[]);
    catalog.books.push(Package::from_files(files).unwrap());
    let size = [1280., 820.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, catalog)));
    d.study_course(0);
    let mut c = Canvas::new().unwrap();
    draw(&mut d, &mut c);
    let old_windows = d.session.windows.len();
    let start = d.session.docs[0]
        .source
        .text()
        .find("19.» «Subject")
        .unwrap();
    let span = Span {
        start,
        end: start + "19.» «Subject".len(),
    };
    d.session.docs[0].annotate(span, "My note".into());
    let marker_width = |d: &Desk| {
        d.session.windows[d.reader().unwrap()]
            .layout
            .items
            .iter()
            .find(|(s, _, _)| s.start == start + 3)
            .unwrap()
            .1
            .2
    };
    assert!(marker_width(&d) > 0.);
    d.apply_catalog(course_catalog());
    draw(&mut d, &mut c);
    assert_eq!(marker_width(&d), 0.);
    assert_eq!(d.session.windows.len(), old_windows);
    let book = &d.session.docs[0];
    assert_eq!(book.notes[0].span, span);
    assert_eq!(book.slice(span), "19. Subject");
    assert_eq!(book.notes[0].text, "My note");
}

#[test]
fn opening_desk_is_authored_by_the_package() {
    let mut files =
        crate::repository::folder(std::path::Path::new("data/library/dooge.latin.losbook"))
            .unwrap();
    let data = files.get_mut("publication.json").unwrap();
    let mut spec: serde_json::Value = serde_json::from_str(data).unwrap();
    spec["word_joiners"] = serde_json::json!("");
    spec["desk"] = serde_json::json!({
        "name":"Composition", "start":"3.2.20",
        "layouts":[{"min_width":0,"min_height":0,"gap":17,"columns":[
            {"weight":1,"rows":[{"widget":{"tool":"reverse"},"weight":1}]},
            {"weight":2,"rows":[{"widget":"reader","weight":1}]}
        ]}]
    });
    *data = spec.to_string();
    let mut catalog = Catalog::scan(&[], &[]);
    catalog.books.push(Package::from_files(files).unwrap());
    let size = [1280., 820.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, catalog)));
    d.study_course(0);
    let s = &d.session;
    assert_eq!(s.name, "Composition");
    assert!(s.notebooks.is_empty());
    assert_eq!(s.windows.len(), 2);
    let dict = &s.windows[0];
    assert_eq!(dict.kind, Dictionary);
    assert_eq!(dict.rect.0, 17.);
    let tool = s.docs[dict.resource.unwrap()]
        .source
        .package()
        .unwrap()
        .component
        .as_ref()
        .unwrap();
    assert_eq!(tool.role, crate::publication::Role::Reverse);
    let reader = &s.windows[1];
    assert_eq!(reader.kind, Reader);
    assert_eq!(reader.rect.2, 2. * dict.rect.2);
    let book = &s.docs[0];
    let pos = book
        .source
        .volume()
        .unwrap()
        .sections
        .iter()
        .position(|a| a == "3.2.20")
        .unwrap();
    assert_eq!(reader.jump, Some(book.paragraphs[pos]));
    assert!(!book.words.iter().any(|&span| book.slice(span) == "Naut-ae"));
}

#[test]
fn delete_desk_requires_confirmation_and_study_recreates_only_views() {
    let size = [1280., 820.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, course_catalog())));
    let mut c = Canvas::new().unwrap();
    d.study_course(0);
    d.add_slip(Slip::new("Local".into()));
    let word = d.session.docs[0].words[0];
    d.session.docs[0].annotate(word, "Shared".into());
    d.session.windows.retain(|w| w.kind != Dictionary);
    for action in [Cancel, Save, ConfirmDelete] {
        click(&mut d, &mut c, Menu(5));
        click(&mut d, &mut c, DeleteDesk);
        if action == Save {
            d.commit(false); // Return must not confirm a destructive action.
        } else {
            click(&mut d, &mut c, action);
        }
        if action != ConfirmDelete {
            assert!(d.session.course.is_some());
            assert_eq!(d.session.slips.len(), 1);
        }
    }
    let saved = d.session.save().unwrap();
    let session = Session::load_with(&saved, |_| course_catalog()).unwrap();
    let mut d = Desk::new(size, Some(session));
    assert_eq!(d.session.name, "Main");
    assert!(d.session.parked.is_empty());
    assert!(d.session.slips.is_empty());
    assert!(d.session.docs[0].note(word).is_some());
    assert_eq!(d.session.notebooks.len(), 1);
    click(&mut d, &mut c, Menu(5));
    draw(&mut d, &mut c);
    assert!(!d.hits.iter().any(|h| h.action == DeleteDesk));
    d.menu = None;
    study_lesson_two(&mut d, &mut c);
    assert_eq!(d.session.notebooks.len(), 1);
    assert_eq!(d.session.windows.len(), 6);
}

#[test]
fn main_stays_protected_across_renames_and_desk_switches() {
    let size = [1100., 740.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, Catalog::scan(&[], &[]))));
    let mut c = Canvas::new().unwrap();
    d.name_desk(true, "Reading");
    d.switch_desk(0);
    click(&mut d, &mut c, Menu(5));
    draw(&mut d, &mut c);
    assert!(!d.hits.iter().any(|h| h.action == DeleteDesk));
    d.name_desk(false, "Home");
    d.name_desk(true, "Writing");
    d.switch_desk(0);
    let saved = d.session.save().unwrap();
    let session = Session::load_with(&saved, |_| Catalog::scan(&[], &[])).unwrap();
    let mut d = Desk::new(size, Some(session));
    assert_eq!(d.session.name, "Reading");
    click(&mut d, &mut c, Menu(5));
    click(&mut d, &mut c, DeleteDesk);
    click(&mut d, &mut c, ConfirmDelete);
    assert_eq!(d.session.name, "Home");
    assert!(d.session.parked_main.is_none());
    assert_eq!(d.session.parked[0].name, "Writing");
    d.editor = Some(Editor::new(Edit::DeleteDesk, String::new()));
    d.commit(true);
    assert_eq!(d.session.name, "Home");
    assert_eq!(d.session.parked.len(), 1);
}

pub(crate) fn diagram_preview(d: &mut Desk, c: &mut Canvas) {
    d.study_course(0);
    let doc = &d.session.docs[0];
    let diagram = doc
        .styles()
        .unwrap()
        .tables
        .iter()
        .find(|t| t.drawing.is_some() && t.plain.contains("Place"))
        .unwrap()
        .span;
    let idx = d.reader().unwrap();
    d.session.windows[idx].jump = Some(diagram.start);
    draw(d, c);
    let word = d
        .hits
        .iter()
        .find_map(|h| match h.action {
            Word(s)
                if s.start >= diagram.start
                    && s.end <= diagram.end
                    && d.session.docs[0].slice(s) == "dē" =>
            {
                Some(s)
            }
            _ => None,
        })
        .expect("preposition label");
    click(d, c, Word(word));
    let grammar = d
        .session
        .windows
        .iter_mut()
        .find(|w| w.kind == Grammar && w.topics(&d.session.docs).iter().any(|t| t.label == "§66"))
        .unwrap();
    let section = grammar
        .topics(&d.session.docs)
        .iter()
        .position(|t| t.label == "§66")
        .unwrap();
    grammar.topic = Some(section);
    grammar.last_topic = section;
    grammar.scroll = 0.;
    d.motion([0., 0.]);
    draw(d, c);
    assert_eq!(d.selected_text(), "dē");
}

#[test]
fn diagram_labels_link_to_the_printed_passage() {
    let size = [1280., 820.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, course_catalog())));
    let mut c = Canvas::new().unwrap();
    diagram_preview(&mut d, &mut c);
    let q = d.session.reader_quote(d.reader().unwrap()).unwrap();
    assert_eq!(q.text, "dē");
    let reader = &d.session.windows[d.reader().unwrap()];
    assert!(
        d.session.docs[0]
            .address(reader.span.unwrap())
            .contains("3.30.")
    );
}

pub(crate) fn table_preview(d: &mut Desk, c: &mut Canvas) {
    d.study_course(0);
    let doc = &d.session.docs[0];
    let at = doc
        .styles()
        .unwrap()
        .tables
        .iter()
        .find(|t| t.plain.starts_with("English cases"))
        .unwrap()
        .span
        .start;
    let idx = d.reader().unwrap();
    d.session.windows[idx].jump = Some(at);
    draw(d, c);
    let word = d
        .hits
        .iter()
        .find_map(|hit| match hit.action {
            Word(s) if d.session.docs[0].slice(s) == "domin-ae" => Some(s),
            _ => None,
        })
        .expect("visible Latin form");
    click(d, c, Word(word));
    let grammar = d
        .session
        .windows
        .iter_mut()
        .find(|w| w.kind == Grammar && w.topics(&d.session.docs).iter().any(|t| t.label == "§33"))
        .unwrap();
    let section = grammar
        .topics(&d.session.docs)
        .iter()
        .position(|t| t.label == "§33")
        .unwrap();
    grammar.topic = Some(section);
    grammar.last_topic = section;
    grammar.scroll = 0.;
    d.motion([0., 0.]);
    draw(d, c);
    assert_eq!(d.selected_text(), "domin-ae");
    let dict = d
        .session
        .windows
        .iter()
        .find(|w| w.kind == Dictionary)
        .unwrap();
    assert!(dict.results().iter().any(|m| m.definition.contains("lady")));
    assert!(d.session.docs[0].address(word).ends_with("3.3.18"));
}

#[test]
fn table_cells_are_selectable_in_reader_and_guide() {
    let size = [1280., 820.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, course_catalog())));
    let mut c = Canvas::new().unwrap();
    table_preview(&mut d, &mut c);
    let doc = &d.session.docs[0];
    let q = d.session.reader_quote(d.reader().unwrap()).unwrap();
    assert_eq!(q.text, "domin-ae");
    for table in &doc.styles().unwrap().tables {
        assert!(!table.plain.contains(['|', '{', '}', '«', '»']));
        for word in table.words() {
            assert_eq!(doc.slice(word.span), &table.plain[word.printed.clone()]);
            if doc.slice(word.span).contains(char::is_alphanumeric) {
                assert!(
                    doc.words
                        .binary_search_by_key(&word.span.start, |s| s.start)
                        .is_ok()
                );
            }
        }
    }
    let r = d
        .hits
        .iter()
        .find_map(|h| {
            let ReferenceWord(index, span) = h.action else {
                return None;
            };
            let w = &d.session.windows[h.window?];
            (w.kind == Grammar && &w.selection.text[index][span.start..span.end] == "domin-ae")
                .then_some(h.rect)
        })
        .expect("Latin form inside the Grammar table");
    d.motion([r.0 + r.2 / 2., r.1 + r.3 / 2.]);
    d.click();
    d.release();
    let q = d.session.excerpt().unwrap();
    assert_eq!(q.text, "domin-ae");
    assert!(q.label.ends_with("§33"));
}

fn grab_block(d: &mut Desk, c: &mut Canvas, kind: Kind, word: &str) -> usize {
    draw(d, c);
    let hit = d
        .hits
        .iter()
        .find(|h| {
            let ClipTable(at) = h.action else {
                return false;
            };
            let w = &d.session.windows[h.window.unwrap()];
            w.kind == kind
                && d.session.docs[0]
                    .table_at(at)
                    .is_some_and(|t| t.plain.contains(word))
        })
        .copied()
        .unwrap_or_else(|| panic!("no handle for {word}"));
    let ClipTable(at) = hit.action else {
        unreachable!()
    };
    d.motion([hit.rect.0 + 10., hit.rect.1 + 10.]);
    draw(d, c);
    assert_eq!(d.hit().unwrap().action, hit.action);
    d.click();
    assert!(d.clipping.is_some());
    at
}

fn drop_block(d: &mut Desk, c: &mut Canvas, x: f32, y: f32) {
    let count = d.session.slips.len();
    d.motion([x + 18., y + 8.]);
    assert!(d.dragging_table());
    draw(d, c);
    assert_eq!(d.session.slips.len(), count);
    d.release();
    assert_eq!(d.session.slips.len(), count + 1);
    draw(d, c);
}

pub(crate) fn clipping_preview(d: &mut Desk, c: &mut Canvas) {
    diagram_preview(d, c);
    d.session.windows.retain(|w| {
        w.kind == Reader
            || w.kind == Dictionary
            || (w.kind == Grammar
                && w.topic
                    .is_some_and(|i| w.topics(&d.session.docs)[i].label == "§66"))
    });
    for w in &mut d.session.windows {
        w.rect = match w.kind {
            Reader => Rect(28., 84., 505., 722.),
            Dictionary => Rect(559., 75., 390., 223.),
            Grammar => Rect(557., 324., 394., 499.),
            _ => unreachable!(),
        };
    }
    grab_block(d, c, Reader, "Place");
    drop_block(d, c, 1001., 73.);
    grab_block(d, c, Grammar, "dominā´rum");
    drop_block(d, c, 978., 395.);
    d.motion([0., 0.]);
    draw(d, c);
}

#[test]
fn whole_table_and_diagram_are_independent_linked_notes() {
    let size = [1440., 900.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, course_catalog())));
    let mut c = Canvas::new().unwrap();
    clipping_preview(&mut d, &mut c);
    arrange_readme(&mut d, "clippings");
    let s = &d.session.slips;
    assert_eq!(s[0].rect.0, 1001.);
    assert_eq!(s[0].limit, 0.);
    assert_eq!(s[1].limit, 0.);
    assert!(
        s[0].page.quotes[0]
            .block
            .as_ref()
            .unwrap()
            .drawing
            .is_some()
    );
    assert!(s[1].page.quotes[0].text.contains("SINGULAR"));
    assert!(s[1].page.quotes[0].text.contains("PLURAL"));
    let at = grab_block(&mut d, &mut c, Reader, "Place");
    d.motion([420., 850.]);
    d.escape();
    d.release();
    assert_eq!(d.session.slips.len(), 2);
    d.session.windows.retain(|w| w.kind == Dictionary);
    let bytes = d.session.save().unwrap();
    let offline = Session::load_with(&bytes, |_| Catalog::scan(&[], &[])).unwrap();
    let mut missing = Desk::new(size, Some(offline));
    draw(&mut missing, &mut c);
    assert!(
        missing.session.slips[0].page.quotes[0]
            .block
            .as_ref()
            .unwrap()
            .drawing
            .is_some()
    );
    let mut restored = Desk::new(size, Session::load_with(&bytes, |_| course_catalog()));
    click(&mut restored, &mut c, SlipCitation(0, 0));
    assert_eq!(
        restored.session.windows.last().unwrap().span.unwrap().start,
        at
    );
    click(&mut restored, &mut c, SlipCitation(1, 0));
    assert!(restored.selected_text().contains("dominā´rum"));
}

#[test]
fn plain_book_can_clip_a_table_without_a_course() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("sample.losbook");
    fs::create_dir(&root).unwrap();
    fs::write(
        root.join("manifest.json"),
        r#"{"schema":2, "id":"sample.french", "work":"sample", "scheme":"paragraph",
        "version":"1.0.0","study_language":"fr","author":"Test","dependencies":[],
        "title":"Conversation","format":"plain","kind":"book","distribution":"private"}"#,
    )
    .unwrap();
    fs::write(root.join("text.txt"), "été summer").unwrap();
    fs::write(root.join("styles.json"),r#"{"schema":3,"bold":[[0,5]],"tables":[{"span":[0,12],"weights":[1,1],"rows":[{"cells":[[1,[[0,5]]],[1,[[6,12]]]]}]}]}"#).unwrap();
    let catalog = Catalog::scan(&[], &[root]);
    assert!(catalog.errors.is_empty(), "{:?}", catalog.errors);
    let size = [980., 720.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, catalog)));
    d.session.windows = vec![Window::new(Reader, Rect(30., 65., 420., 480.), 0, None)];
    let mut c = Canvas::new().unwrap();
    grab_block(&mut d, &mut c, Reader, "été");
    drop_block(&mut d, &mut c, 600., 210.);
    let q = &d.session.slips[0].page.quotes[0];
    assert_eq!(q.text, "été\tsummer");
    assert!(q.label.contains("Conversation"));
    assert!(q.block.as_ref().unwrap().words().next().unwrap().bold);
    let before = d.session.slips[0].rect;
    drag_note(&mut d, &mut c, ResizeSlip(0), -22., -35.);
    assert!(d.session.slips[0].rect.2 < before.2);
    assert!(d.session.slips[0].limit > 0.);
    click(&mut d, &mut c, SlipText(0));
    d.page_key(WritingKey::SelectAll, false);
    let copied = d.copy_page().unwrap();
    assert!(copied.plain.contains("été\tsummer"));
    d.write_page("test");
    d.page_key(WritingKey::Undo, false);
    assert!(d.session.slips[0].page.quotes[0].block.is_some());
    d.escape();
    grab_block(&mut d, &mut c, Reader, "été");
    d.release();
    assert_eq!(d.session.slips.len(), 2);
}

fn drop_block_on_page(d: &mut Desk, c: &mut Canvas, point: [f32; 2]) {
    let notes = d.session.slips.len();
    d.motion(point);
    assert!(d.over_writing_surface());
    assert!(d.drop_notebook().is_some());
    draw(d, c);
    d.release();
    assert_eq!(d.session.slips.len(), notes);
    assert!(d.writing());
    draw(d, c);
}

pub(crate) fn notebook_clippings_preview(d: &mut Desk, c: &mut Canvas) {
    diagram_preview(d, c);
    d.session.windows.retain(|w| {
        matches!(w.kind, Reader | Dictionary | Notebook)
            || w.topic
                .is_some_and(|i| w.topics(&d.session.docs)[i].label == "§66")
    });
    let page = Rect(496., 75., 462., 751.);
    for w in &mut d.session.windows {
        w.rect = match w.kind {
            Reader => Rect(24., 88., 449., 740.),
            Dictionary => Rect(992., 81., 402., 220.),
            Grammar => Rect(980., 333., 435., 482.),
            Notebook => page,
            _ => unreachable!(),
        };
    }
    let i = d
        .session
        .windows
        .iter()
        .position(|w| w.kind == Notebook)
        .unwrap();
    d.raise(i);
    click(d, c, Menu(10));
    click(d, c, NameChapter(true));
    d.editor.as_mut().unwrap().insert("The ablative");
    d.commit(false);
    d.write_page("Where does the motion start?\nAll three take the ablative.");
    grab_block(d, c, Reader, "Place");
    let body = NotebookView::page_rect(page);
    let y = d
        .session
        .windows
        .iter()
        .find_map(|w| w.notebook.as_ref())
        .unwrap()
        .rows[0]
        .y;
    drop_block_on_page(d, c, [body.0 + body.2 - 3., y]);
    d.motion([body.0 + 12., body.1 + body.3 - 15.]);
    d.click();
    d.release();
    d.write_page(" What happens to the adjective when the noun changes case?");
    grab_block(d, c, Grammar, "ADJECTIVE");
    drop_block_on_page(d, c, [body.0 + 20., body.1 + body.3 - 15.]);
    d.write_page(
        "dē dominā bonā  ·  about the good lady\ndē dominīs bonīs  ·  about the good ladies",
    );
    grab_block(d, c, Grammar, "dominā´rum");
    drop_block(d, c, 978., 342.);
    d.session.windows.retain(|w| w.kind != Grammar);
    d.active_slip = Some(0);
    d.session.slips[0].view.place(0, false);
    d.write_page("First declension  ·  domina bona");
    let end = d.session.slips[0].page.text.len();
    d.session.slips[0].view.place(end, false);
    d.write_page("Ablative endings to remember   −ā  /  −īs");
    d.escape();
    let i = d.reader().unwrap();
    let at = d.session.docs[0]
        .styles()
        .unwrap()
        .tables
        .iter()
        .find(|t| t.plain.contains("Place") && t.drawing.is_some())
        .unwrap()
        .span
        .end
        + 2;
    d.session.windows[i].jump = Some(at);
    d.session.windows[i].span = None;
    draw(d, c);
    let word = d
        .hits
        .iter()
        .find_map(|h| match h.action {
            Word(span) if span.start >= at && d.session.docs[0].slice(span) == "dē" => Some(span),
            _ => None,
        })
        .unwrap();
    click(d, c, Word(word));
    d.motion([0., 0.]);
    draw(d, c);
}

#[test]
fn notebook_clippings_keep_layout_and_source_through_edits_and_reopen() {
    let size = [1440., 900.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, course_catalog())));
    let mut c = Canvas::new().unwrap();
    notebook_clippings_preview(&mut d, &mut c);
    arrange_readme(&mut d, "notebook-clippings");
    assert_eq!(d.session.slips.len(), 1);
    assert_eq!(d.session.slips[0].limit, 0.);
    let i = d
        .session
        .windows
        .iter()
        .position(|w| w.kind == Notebook)
        .unwrap();
    d.raise(i);
    let quotes = |d: &Desk| d.session.notebooks[0].chapters[1].quotes.len();
    d.page_key(WritingKey::Undo, false);
    d.page_key(WritingKey::Undo, false);
    assert_eq!(quotes(&d), 1);
    d.page_key(WritingKey::Redo, false);
    d.page_key(WritingKey::Redo, false);
    assert_eq!(quotes(&d), 2);
    draw(&mut d, &mut c);
    let page = d
        .session
        .windows
        .iter()
        .find_map(|w| w.notebook.as_ref())
        .unwrap();
    let chapter = &d.session.notebooks[page.book].chapters[page.chapter];
    assert_eq!(chapter.quotes.len(), 2);
    assert!(
        chapter
            .text
            .starts_with(&format!("Where does the motion start?{OBJECT}\nAll three"))
    );
    assert!(chapter.text.contains(&format!("case?{OBJECT}dē dominā")));
    let saved = d.session.save().unwrap();
    let mut reopened = Desk::new(size, Session::load_with(&saved, |_| course_catalog()));
    for (n, q) in chapter.quotes.iter().enumerate() {
        click(&mut reopened, &mut c, OpenCitation(page.chapter, n));
        assert_eq!(reopened.selected_text(), q.text);
    }
    let mut offline = Desk::new(
        size,
        Session::load_with(&saved, |_| Catalog::scan(&[], &[])),
    );
    draw(&mut offline, &mut c);
    let stored = &offline.session.notebooks[page.book].chapters[page.chapter];
    assert!(stored.quotes[0].block.as_ref().unwrap().drawing.is_some());
    assert!(
        stored.quotes[1]
            .block
            .as_ref()
            .unwrap()
            .plain
            .contains("ADJECTIVE")
    );
}

#[test]
fn greek_parallel_reading_and_forms() {
    let catalog = Catalog::scan(
        &[],
        &[
            "data/library/nestle.losbook".into(),
            "data/library/berean.losbook".into(),
            "data/library/dodson.losbook".into(),
        ],
    );
    assert!(catalog.errors.is_empty(), "{:?}", catalog.errors);
    let d = Desk::new([1280., 820.], Some(Desk::fresh([1280., 820.], catalog)));
    let get = |id: &str| {
        d.session
            .docs
            .iter()
            .find(|doc| doc.edition_id() == id)
            .unwrap()
    };
    let (gr, en) = (get("bible.nt.nestle1904"), get("bible.nt.bsb"));
    assert!(gr.related(en));
    assert_eq!(gr.paragraphs.len(), 7943);
    assert_eq!(en.paragraphs.len(), 7941);
    let row = |doc: &Document, a: &str| {
        doc.source
            .volume()
            .unwrap()
            .sections
            .iter()
            .position(|s| s == a)
            .unwrap()
    };
    let john = row(gr, "4.1.1");
    let pos = gr.paragraphs[john];
    assert_eq!(
        gr.address(Span {
            start: pos,
            end: pos + 2
        }),
        "John 1:1"
    );
    assert_eq!(gr.corresponding(john, en), Some(row(en, "4.1.1")));
    assert_eq!(gr.corresponding(row(gr, "4.5.4"), en), None);
    assert_eq!(
        gr.corresponding(row(gr, "25.1.15"), en),
        Some(row(en, "25.1.14"))
    );
    assert_eq!(
        en.corresponding(row(en, "8.13.14"), gr),
        Some(row(gr, "8.13.13"))
    );
    let dic = &get("dodson.nt").source.package().unwrap().entries;
    for q in ["ἀρχῇ", "α\u{313}ρχη\u{342}\u{345}", "ΑΡΧΗ"] {
        assert!(
            dic.lookup(q)
                .iter()
                .any(|m| m.head == "ἀρχή" && m.definition.contains("dative singular"))
        );
    }
    assert!(
        dic.lookup("ἦν")
            .iter()
            .any(|m| m.head == "εἰμί" && m.definition.contains("imperfect"))
    );
    assert!(dic.lookup("ΛΟΓΟΣ").iter().any(|m| m.head == "λόγος"));
    assert!(dic.lookup("Θεὸς").iter().any(|m| m.head == "θεός"));
    assert!(dic.lookup("ὁ").iter().all(|m| m.head == "ὁ"));
}

#[test]
fn greek_installs_and_reopens_offline() {
    install_greek("data/catalog");
}

#[test]
#[ignore = "downloads the Greek text, two translations and Dodson over HTTPS"]
fn live_greek_library() {
    install_greek(include_str!("../../data/library-origin.txt").trim());
}

fn install_greek(origin: &str) {
    let dir = tempfile::tempdir().unwrap();
    let key =
        ed25519_dalek::VerifyingKey::from_bytes(include_bytes!("../../data/catalog.pub")).unwrap();
    let store = Store::open(dir.path().into(), origin.into(), key).unwrap();
    let mut catalog = store.attach(Catalog::scan(&[], &[]), true);
    for id in [
        "bible.nt.nestle1904",
        "bible.nt.bsb",
        "bible.nt.luther1912",
        "dodson.nt",
    ] {
        assert!(catalog.errors.is_empty(), "{:?}", catalog.errors);
        let store = catalog.store.take().unwrap();
        let index = store
            .index
            .resources
            .iter()
            .position(|r| r.meta.id == id)
            .unwrap();
        catalog = store.run(Change::Install(index), &[]).unwrap();
    }
    drop(catalog);
    let offline = Store::open(dir.path().into(), "unavailable".into(), key)
        .unwrap()
        .attach(Catalog::scan(&[], &[]), false);
    assert!(offline.errors.is_empty(), "{:?}", offline.errors);
    assert_eq!(offline.books.len(), 4);
    let size = [1440., 900.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, offline)));
    let rows = Browser::default().rows(&d.session.docs);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].translations.len(), 2);
    let mut c = Canvas::new().unwrap();
    john_preview(&mut d, &mut c);
}

pub(crate) fn john_preview(d: &mut Desk, c: &mut Canvas) {
    let doc = |id: &str| {
        d.session
            .docs
            .iter()
            .position(|doc| doc.edition_id() == id)
            .unwrap()
    };
    let gr = doc("bible.nt.nestle1904");
    let en = doc("bible.nt.bsb");
    let lex = doc("dodson.nt");
    let john = |id: usize| {
        let d = &d.session.docs[id];
        d.paragraphs[d
            .source
            .volume()
            .unwrap()
            .sections
            .iter()
            .position(|a| a == "4.1.1")
            .unwrap()]
    };
    let (start, translation) = (john(gr), john(en));
    d.session.windows.clear();
    d.session.positions.insert(gr, start);
    d.parallel(gr, en);
    assert_eq!(d.session.position(en), translation);
    d.open(Dictionary, lex, None);
    assert_eq!(d.session.windows.last().unwrap().resource, Some(lex));
    for w in &mut d.session.windows {
        w.rect = if w.kind == Dictionary {
            Rect(1020., 58., 404., 790.)
        } else if w.doc == gr {
            Rect(16., 58., 486., 790.)
        } else {
            Rect(518., 58., 486., 790.)
        };
    }
    let word = *d.session.docs[gr]
        .words
        .iter()
        .find(|w| w.start > start)
        .unwrap();
    click(d, c, Word(word));
    draw(d, c);
    let w = d
        .session
        .windows
        .iter()
        .find(|w| w.kind == Dictionary)
        .unwrap();
    let positions = |doc: usize| {
        let w = d
            .session
            .windows
            .iter()
            .find(|w| w.kind == Reader && w.doc == doc)
            .unwrap();
        assert!(w.layout.peer.is_some());
        let row = d.session.docs[doc].row(d.session.position(doc));
        d.session.docs[doc].paragraphs[row..row + 12]
            .iter()
            .map(|&start| {
                let i = w.layout.items.partition_point(|(s, _, _)| s.start < start);
                w.layout.items[i].1.1.round() as i32
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(positions(gr), positions(en));
    assert_eq!(w.results()[0].head, "ἀρχή");
    assert!(w.results()[0].definition.contains("dative"));
    d.motion([0., 0.]);
}

pub(crate) fn white_preview(d: &mut Desk, c: &mut Canvas) {
    d.study_course(0);
    let doc = &d.session.docs[0];
    let row = doc
        .source
        .volume()
        .unwrap()
        .sections
        .iter()
        .position(|s| s == "1.76.139")
        .unwrap();
    let (start, pos) = (
        doc.paragraphs[row],
        doc.source.text()[doc.paragraphs[row]..]
            .find("Ξενοφῶν")
            .unwrap()
            + doc.paragraphs[row],
    );
    d.session.windows.last_mut().unwrap().jump = Some(start);
    draw(d, c);
    click(d, c, Word(doc_word(d, pos)));
    draw(d, c);
    let dictionary = d
        .session
        .windows
        .iter()
        .find(|w| w.kind == Dictionary)
        .unwrap();
    assert_eq!(dictionary.query(), "Ξενοφῶν");
    assert!(
        dictionary
            .results()
            .iter()
            .any(|e| e.definition.contains("Xenophon"))
    );
    d.motion([0., 0.]);
}

#[test]
fn white_study_keeps_the_alphabet_and_tracks_lessons() {
    for size in [[1600., 1000.], [1280., 820.], [860., 610.]] {
        let catalog = Catalog::scan(&[], &["data/library/white.losbook".into()]);
        assert!(catalog.errors.is_empty(), "{:?}", catalog.errors);
        let mut d = Desk::new(size, Some(Desk::fresh(size, catalog)));
        let mut c = Canvas::new().unwrap();
        white_preview(&mut d, &mut c);
        arrange_readme(&mut d, "white");
        for turn in [false, true] {
            if turn {
                click(&mut d, &mut c, Turn(1));
                draw(&mut d, &mut c);
            }
            let script = d
                .session
                .windows
                .iter()
                .find(|w| {
                    w.resource.is_some_and(|i| {
                        d.session.docs[i].source.package().unwrap().meta.kind == Resource::Script
                    })
                })
                .unwrap();
            assert_eq!(script.topic, Some(0));
            let t = &script.topics(&d.session.docs)[0];
            assert_eq!(t.tables[0].1.rows.len(), 25);
            assert!(t.body.contains("Sigma") && t.body.contains('ς'));
            if size[0] > 1000. {
                let n = if turn { 77 } else { 76 };
                assert!(
                    d.session
                        .windows
                        .iter()
                        .any(|w| w.lesson == Some(n) && w.topic == Some(n as usize - 1))
                );
            }
        }
    }
}

pub(crate) fn white_notebook(d: &mut Desk, c: &mut Canvas) {
    drop_words(d, c, Reader, 7, 21);
    d.write_page("Who is giving the watchword? Compare Xenophon, Anabasis 1.8.");
    let doc = &d.session.docs[0];
    let pos = doc.source.text().find("Ξενοφῶν Ἀθηναῖος, πελάσ").unwrap();
    click(d, c, Word(doc_word(d, pos)));
    d.motion([0., 0.]);
    draw(d, c);
}

pub(crate) fn german_filter_preview(d: &mut Desk, c: &mut Canvas) {
    let target = d
        .session
        .languages(true)
        .iter()
        .position(|l| l == "de")
        .unwrap();
    click(d, c, Menu(11));
    click(d, c, TargetLanguage(target));
    draw(d, c);
    d.motion([0., 0.]);
}

#[test]
fn library_study_and_output_languages_are_independent() {
    let dir = tempfile::tempdir().unwrap();
    let size = [1280., 820.];
    let mut d = Desk::new(
        size,
        Some(Desk::fresh(size, crate::repository::sample(dir.path()))),
    );
    let mut c = Canvas::new().unwrap();
    let find = |d: &mut Desk| {
        let page = d.browser().unwrap().current.clone();
        let store = d.session.store.as_ref().unwrap();
        page.results(store)
            .iter()
            .map(|row| store.index.resources[row.target].meta.id.clone())
            .collect::<Vec<_>>()
    };
    german_filter_preview(&mut d, &mut c);
    let greek = d
        .session
        .languages(false)
        .iter()
        .position(|l| l == "grc")
        .unwrap();
    let latin = d
        .session
        .languages(false)
        .iter()
        .position(|l| l == "la")
        .unwrap();
    let en = d
        .session
        .languages(true)
        .iter()
        .position(|l| l == "en")
        .unwrap();
    click(&mut d, &mut c, Menu(6));
    click(&mut d, &mut c, Language(greek));
    assert_eq!(find(&mut d), ["bible.nt.luther1912"]);
    click(&mut d, &mut c, Menu(11));
    click(&mut d, &mut c, TargetLanguage(en));
    let results = find(&mut d);
    assert!(results.iter().any(|id| id == "bible.nt.bsb"));
    assert!(!results.iter().any(|id| id == "bible.nt.luther1912"));
    d.navigate(-1);
    click(&mut d, &mut c, Menu(6));
    click(&mut d, &mut c, Language(latin));
    assert_eq!(find(&mut d), ["wikibooks.latein.anfang"]);
    click(&mut d, &mut c, Category(Resource::Dictionary));
    assert_eq!(find(&mut d), ["freedict.lat-deu"]);
    click(&mut d, &mut c, Category(Resource::Grammar));
    assert_eq!(find(&mut d), ["wikibooks.latein.grammatik"]);
}

#[test]
fn german_latin_desk_prefers_the_course_language() {
    let paths = [
        "anfang",
        "bennett",
        "whitaker",
        "freedict.lat-deu",
        "grammatik",
    ]
    .map(|p| format!("data/library/{p}.losbook").into());
    let catalog = Catalog::scan(&[], &paths);
    assert!(catalog.errors.is_empty(), "{:?}", catalog.errors);
    let size = [1500., 940.];
    let mut d = Desk::new(size, Some(Desk::fresh(size, catalog)));
    let mut c = Canvas::new().unwrap();
    let idx = |d: &Desk, id: &str| {
        d.session
            .docs
            .iter()
            .position(|doc| doc.source.package().unwrap().meta.id == id)
            .unwrap()
    };
    let course = idx(&d, "wikibooks.latein.anfang");
    let grammar = idx(&d, "wikibooks.latein.grammatik");
    let dictionary = idx(&d, "freedict.lat-deu");
    d.browse();
    d.local_detail(course);
    click(&mut d, &mut c, Study(course));
    draw(&mut d, &mut c);
    for i in [grammar, dictionary] {
        assert!(d.session.windows.iter().any(|w| w.resource == Some(i)));
    }
    let doc = &d.session.docs[course];
    assert_eq!(doc.source.volume().unwrap().chapters.len(), 40);
    let dict = d.session.docs[dictionary].source.package().unwrap();
    assert!(
        dict.entries
            .lookup("forum")
            .iter()
            .any(|m| m.definition.contains("Marktplatz"))
    );
    assert!(
        dict.entries
            .lookup("amare")
            .iter()
            .any(|m| m.definition.contains("lieben"))
    );
    let w = d
        .session
        .windows
        .iter()
        .find(|w| w.resource == Some(grammar))
        .unwrap();
    assert!(w.lexicon_id(&d.session.docs).is_none());
    let i = d
        .session
        .windows
        .iter()
        .position(|w| w.resource == Some(dictionary))
        .unwrap();
    d.raise(i);
    d.session.windows.last_mut().unwrap().visit("forum");
    let english = idx(&d, "whitaker.words.la.en");
    for selected in [english, dictionary] {
        click(&mut d, &mut c, Menu(7));
        click(&mut d, &mut c, PickResource(selected));
        draw(&mut d, &mut c);
        let w = d.session.windows.last().unwrap();
        assert_eq!(w.resource, Some(selected));
        assert_eq!(w.query(), "forum");
        assert!(!w.results().is_empty());
        assert_eq!(
            w.results()
                .iter()
                .any(|m| m.definition.contains("Marktplatz")),
            selected == dictionary
        );
    }
}

#[test]
fn switch_parallel_reading_between_german_and_english() {
    let paths =
        ["nestle", "berean", "luther"].map(|name| format!("data/library/{name}.losbook").into());
    let size = [1440., 900.];
    let catalog = Catalog::scan(&[], &paths);
    assert!(catalog.errors.is_empty(), "{:?}", catalog.errors);
    let mut d = Desk::new(size, Some(Desk::fresh(size, catalog)));
    let mut browser = Browser::default();
    browser.current.language = Some("grc".to_owned());
    let all = browser.rows(&d.session.docs);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].translations.len(), 2);
    let gr = all[0].primary;
    for (language, first_words) in [
        ("de", "Im Anfang war das Wort"),
        ("en", "In the beginning was the Word"),
    ] {
        browser.current.target_language = Some(language.to_owned());
        let rows = browser.rows(&d.session.docs);
        assert_eq!(rows.len(), 1);
        let other = rows[0].target;
        assert_eq!(rows[0].primary, gr);
        assert_eq!(rows[0].translations, [other]);
        d.session.windows.clear();
        let original = &d.session.docs[gr];
        let john = original
            .source
            .volume()
            .unwrap()
            .sections
            .iter()
            .position(|a| a == "4.1.1")
            .unwrap();
        d.session.positions.insert(gr, original.paragraphs[john]);
        d.parallel(gr, other);
        let text = &d.session.docs[other].source.text()[d.session.position(other)..];
        assert!(
            text.starts_with(first_words),
            "{language}: {}",
            text.chars().take(42).collect::<String>()
        );
    }
}

#[test]
fn account_menu_and_private_submission_boundary() {
    let mut d = desk();
    let mut c = Canvas::new().unwrap();
    click(&mut d, &mut c, Menu(12));
    draw(&mut d, &mut c);
    for a in [Login(false), Login(true)] {
        assert!(d.hits.iter().any(|hit| hit.action == a));
    }
    d.account.name = Some("Test account".into());
    draw(&mut d, &mut c);
    for a in [Logout, Submissions] {
        assert!(d.hits.iter().any(|hit| hit.action == a));
    }
    assert!(
        !String::from_utf8(d.session.save().unwrap())
            .unwrap()
            .contains("Test account")
    );
    d.escape();
    d.author(None, false);
    d.editor.as_mut().unwrap().insert("Test");
    d.next_field(false);
    d.editor.as_mut().unwrap().insert("jap");
    click(&mut d, &mut c, PickLanguage(Field::Language, "ja"));
    let f = d.form.as_mut().unwrap();
    f.set(Field::Output, "Español");
    assert_eq!(f.book.meta.study_language, "ja");
    assert_eq!(f.book.meta.target_language(), Some("es"));
    release_info(&mut f.book);
    f.book.meta.distribution = Distribution::Community;
    f.book.rows[0].text = "Test".into();
    f.evidence = "Private evidence".into();
    assert!(f.submission().is_err());
    f.confirmed = true;
    f.human = true;
    assert!(f.submission().is_err());
    d.form_click(FinishWritten);
    let f = d.form.as_mut().unwrap();
    assert!(!f.confirmed && !f.human);
    f.confirmed = true;
    f.human = true;
    let body: serde_json::Value = serde_json::from_slice(&f.submission().unwrap()).unwrap();
    assert_eq!(body["files"].as_object().unwrap().len(), 2);
    assert!(!body["files"].to_string().contains("Private evidence"));
    assert_eq!(body["evidence"], "Private evidence");
}

/// Exercise the private editorial set using exactly the normal reader and session format.
/// The launcher creates a separate, new home for each review.
#[test]
#[ignore = "requires extracted review editions and an isolated LANGUAGEOS_HOME"]
fn preview_collection_desks() {
    use std::io::Write;
    let home = std::path::PathBuf::from(std::env::var_os("LANGUAGEOS_HOME").unwrap());
    let size = [1280., 820.];
    let catalog = Catalog::local(&[]);
    assert!(catalog.errors.is_empty(), "{:?}", catalog.errors);
    let mut d = Desk::new(size, Some(Desk::fresh(size, catalog)));
    let mut canvas = Canvas::new().unwrap();
    let layouts: std::collections::BTreeMap<String, Vec<String>> =
        serde_json::from_slice(&fs::read("tools/preview-desks.json").unwrap()).unwrap();
    for (name, ids) in &layouts {
        let docs: Vec<_> = ids
            .iter()
            .map(|id| {
                d.session
                    .docs
                    .iter()
                    .position(|doc| doc.source.package().is_some_and(|p| &p.meta.id == id))
                    .unwrap_or_else(|| panic!("Missing {id}"))
            })
            .collect();
        if docs.len() == 1 {
            d.study_course(docs[0]);
        } else {
            d.create_desk(name);
            let width = if docs.len() == 4 { 387. } else { 774. };
            for (&doc, (kind, rect)) in docs.iter().zip([
                (Reader, Rect(12., 49., width, 758.)),
                (Dictionary, Rect(798., 49., 470., 345.)),
                (Grammar, Rect(798., 406., 470., 401.)),
                (Reader, Rect(411., 49., 375., 758.)),
            ]) {
                assert!(kind.accepts(d.session.docs[doc].source.package().unwrap()));
                let mut w = Window::new(kind, rect, doc, None);
                if kind != Reader {
                    w.choose(Some(doc));
                }
                d.session.windows.push(w);
            }
        }
        draw(&mut d, &mut canvas);
        assert!(d.session.windows.iter().any(|w| w.kind == Reader));
    }
    let data = d.session.save().unwrap();
    let saved = Session::load_with(&data, Catalog::local).unwrap();
    assert_eq!(saved.parked.len(), layouts.len());
    assert!(saved.issues.is_empty());
    fs::File::create_new(home.join("desks.json"))
        .unwrap()
        .write_all(&data)
        .unwrap();
}

#[test]
fn news_window_opens_the_edition_and_restores_its_layout() {
    let dir = tempfile::tempdir().unwrap();
    let size = [1080., 740.];
    let session = Desk::fresh(size, crate::repository::sample(dir.path()));
    let mut d = Desk::new(size, Some(session));
    let mut c = Canvas::new().unwrap();
    click(&mut d, &mut c, Menu(0));
    click(&mut d, &mut c, WhatsNew);
    click(&mut d, &mut c, WhatsNew);
    assert_eq!(
        d.session.windows.iter().filter(|w| w.kind == News).count(),
        1
    );
    let post = d
        .news
        .posts
        .iter()
        .position(|p| !p.editions.is_empty())
        .unwrap();
    click(&mut d, &mut c, NewsList(post));
    let expected = d.news.posts[post].editions[0].id.clone();
    click(&mut d, &mut c, NewsLink(post, Some(0)));
    let page = &d.browser().unwrap().current;
    assert_eq!(page.listing.as_deref(), Some(expected.as_str()));
    assert_eq!(page.destination, Destination::Discover);
    click(&mut d, &mut c, WhatsNew);
    click(&mut d, &mut c, Zoom(1));
    let w = d.session.windows.last_mut().unwrap();
    assert_eq!(w.kind, News);
    assert_eq!(w.zoom, 1);
    w.rect = Rect(50., 60., 340., 230.);
    draw(&mut d, &mut c);
    d.motion([155., 210.]);
    assert!(d.scroll_by(4000.));
    draw(&mut d, &mut c);
    let w = d.session.windows.last().unwrap();
    assert!((w.scroll - w.limit).abs() < 0.01);
    assert!(w.limit > 0.);
    assert!(!d.hits.iter().any(|h| h.action == NewsLink(post, Some(0))));
    let bytes = d.session.save().unwrap();
    let restored = Session::load_with(&bytes, |_| crate::repository::sample(dir.path())).unwrap();
    assert_eq!(restored.windows.last().unwrap().kind, News);
    click(&mut d, &mut c, Close);
    assert_eq!(
        d.browser().unwrap().current.listing.as_deref(),
        Some(expected.as_str())
    );
}

#[test]
fn arrange_handles_news_alongside_the_notebook() {
    let mut d = desk();
    let mut c = Canvas::new().unwrap();
    d.open(Notebook, 0, None);
    d.show_news();
    click(&mut d, &mut c, Menu(2));
    click(&mut d, &mut c, Arrange);
    assert_eq!(d.session.windows.last().unwrap().kind, News);
    assert!(d.session.windows.iter().any(|w| w.kind == Notebook));
}
