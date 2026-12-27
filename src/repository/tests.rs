// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::{Catalog, Desk, Session};
use serde_json::json;

// Tiny fixtures exercise the same publish, verify and install path as the shipped books.
fn resource(root: &Path, id: &str, version: &str, text: &str, deps: serde_json::Value) {
    let dir = root.join(format!("{id}.losbook"));
    fs::create_dir_all(&dir).unwrap();
    let meta = json!({"schema":2,"id":id,"title":id,"version":version,"work":id,
        "scheme":id,"dependencies":deps,"kind":"book","format":"plain","study_language":"en",
        "author":"Test author","source":"Test fixture","license":"CC0","credit":"Test","rights_holder":"Test","distribution":"community"});
    fs::write(dir.join("manifest.json"), meta.to_string()).unwrap();
    fs::write(dir.join("text.txt"), text).unwrap();
}
fn empty() -> Catalog {
    Catalog::scan(&[], &[])
}

#[test]
fn failed_update_preserves_active_copy_and_success_replaces_it() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let source = dir.path().join("source");
    let out = dir.path().join("public");
    let local = dir.path().join("local");
    let key = SigningKey::from_bytes(&[3; 32]);
    let open = || {
        Store::open(
            local.clone(),
            out.to_string_lossy().into(),
            key.verifying_key(),
        )
        .unwrap()
        .attach(empty(), true)
    };
    resource(&source, "test", "1.0.0", "Original.", json!([]));
    publish(&source, &out, 1, &key)?;
    let first = fs::read(out.join("catalog.json"))?;
    let state = open().store.unwrap().run(Change::Install(0), &[])?;
    let installed = local.join(state.store.as_ref().unwrap().active("test").unwrap().path());
    let mut session = Desk::fresh([1000., 740.], state);
    let word = session.docs[0].words[0];
    session.docs[0].annotate(word, "My note".into());
    let saved = session.save()?;
    resource(&source, "test", "1.0.0", "Revised.", json!([]));
    assert!(publish(&source, &out, 2, &key).is_err());
    assert_eq!(first, fs::read(out.join("catalog.json"))?);
    resource(&source, "test", "1.1.0", "Revised.", json!([]));
    publish(&source, &out, 2, &key)?;
    let second = fs::read(out.join("catalog.json"))?;
    let catalog = open();
    let store = catalog.store.unwrap();
    assert!(store.updates(0));
    let path = out.join(store.index.resources[0].path());
    let archive = fs::read(&path)?;
    fs::write(&path, vec![0; archive.len()])?;
    let before = fs::read(local.join("installed.json"))?;
    assert!(store.clone().run(Change::Install(0), &[]).is_err());
    assert_eq!(before, fs::read(local.join("installed.json"))?);
    assert_eq!(open().books[0].text, "Original.");
    fs::write(&path, archive)?;
    let next = store.run(Change::Install(0), &[])?;
    assert_eq!(next.books[0].text, "Revised.");
    let updated = next.store.unwrap();
    assert!(!updated.updates(0));
    assert!(!installed.exists());
    let receipt: serde_json::Value =
        serde_json::from_slice(&fs::read(local.join("installed.json"))?)?;
    assert_eq!(receipt.as_object().unwrap().len(), 1);
    assert_eq!(receipt["active"]["test"]["meta"]["version"], "1.1.0");
    let session = Session::load_with(&saved, |_| open()).unwrap();
    assert!(!session.docs[0].source.available());
    assert!(session.docs[1].notes.is_empty());
    assert_eq!(session.docs[0].notes[0].text, "My note");
    // Invalid signatures, stale snapshots and offline restarts all keep the last good index.
    let mut tampered: serde_json::Value = serde_json::from_slice(&second)?;
    tampered["catalog"]["revision"] = json!(3);
    for data in [serde_json::to_vec(&tampered)?, first] {
        fs::write(out.join("catalog.json"), data)?;
        let catalog = open();
        assert_eq!(catalog.store.unwrap().index.revision, 2);
        assert_eq!(catalog.errors.len(), 1);
    }
    fs::rename(&out, dir.path().join("unavailable"))?;
    let offline = open();
    assert_eq!(offline.books[0].text, "Revised.");
    Ok(())
}

#[test]
fn dependencies_are_atomic_and_checked_in_both_directions() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let source = dir.path().join("source");
    let out = dir.path().join("public");
    let local = dir.path().join("local");
    let key = SigningKey::from_bytes(&[4; 32]);
    let root = || {
        Store::open(
            local.clone(),
            out.to_string_lossy().into(),
            key.verifying_key(),
        )
        .unwrap()
        .attach(empty(), true)
        .store
        .unwrap()
    };
    resource(
        &source,
        "a",
        "1.0.0",
        "One.",
        json!([{"id":"b","requirement":"^1"}]),
    );
    assert!(publish(&source, &out, 1, &key).is_err());
    resource(
        &source,
        "b",
        "1.0.0",
        "Two.",
        json!([{"id":"a","requirement":"*"}]),
    );
    assert!(publish(&source, &out, 1, &key).is_err());
    resource(&source, "b", "1.0.0", "Two.", json!([]));
    publish(&source, &out, 1, &key)?;
    let store = root();
    assert_eq!(store.plan(0)?.len(), 2);
    let dep = out.join(store.index.resources[1].path());
    let bytes = fs::read(&dep)?;
    fs::write(&dep, b"missing")?;
    assert!(store.clone().run(Change::Install(0), &[]).is_err());
    assert!(!local.join("installed.json").exists());
    fs::write(&dep, bytes)?;
    assert_eq!(store.run(Change::Install(0), &[])?.books.len(), 2);
    resource(
        &source,
        "a",
        "2.0.0",
        "Three.",
        json!([{"id":"b","requirement":"^2"}]),
    );
    resource(&source, "b", "2.0.0", "Four.", json!([]));
    publish(&source, &out, 2, &key)?;
    assert!(root().plan(1).is_err());
    assert_eq!(root().plan(0)?.len(), 2);
    let catalog = root().run(Change::Install(0), &[])?;
    assert!(catalog.books.iter().all(|b| b.meta.version == "2.0.0"));
    Ok(())
}

#[test]
fn refuse_invalid_archives_and_unversioned_packages() -> Result<()> {
    let dir = tempfile::tempdir()?;
    resource(dir.path(), "test", "1.0.0", "Sample", json!([]));
    let path = dir.path().join("test.losbook");
    let manifest = fs::read(path.join("manifest.json"))?;
    for name in ["../text.txt", "/text.txt", "plugin.exe", "text.txt/child"] {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        zip.start_file("manifest.json", zip::write::SimpleFileOptions::default())?;
        zip.write_all(&manifest)?;
        zip.start_file(name, zip::write::SimpleFileOptions::default())?;
        zip.write_all(b"Hidden")?;
        assert!(archive::unpack(&zip.finish()?.into_inner()).is_err());
    }
    let mut meta: serde_json::Value = serde_json::from_slice(&manifest)?;
    meta.as_object_mut().unwrap().remove("schema");
    fs::write(path.join("manifest.json"), meta.to_string())?;
    assert!(Package::load(&path).is_err());
    Ok(())
}

#[test]
#[ignore = "requires a loopback socket"]
fn downloads_signed_catalog_and_archive_over_http() -> Result<()> {
    use std::{
        io::{BufRead, BufReader},
        net::TcpListener,
    };
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let origin = format!("http://{}", listener.local_addr()?);
    let dir = tempfile::tempdir()?;
    let key = VerifyingKey::from_bytes(include_bytes!("../../data/catalog.pub"))?;
    let expected = Index::verify(&fs::read("data/catalog/catalog.json")?, &key)?;
    let caesar = expected
        .resources
        .iter()
        .position(|r| r.meta.title == "De bello Gallico")
        .unwrap();
    let paths = ["catalog.json".to_owned(), expected.resources[caesar].path()];
    let server = std::thread::spawn(move || -> Result<()> {
        for path in paths {
            let (mut stream, _) = listener.accept()?;
            let mut reader = BufReader::new(&stream);
            let mut line = String::new();
            reader.read_line(&mut line)?;
            ensure!(
                line.starts_with(&format!("GET /{path} ")),
                "Unexpected request"
            );
            for header in reader.lines() {
                if header?.is_empty() {
                    break;
                }
            }
            let bytes = fs::read(Path::new("data/catalog").join(path))?;
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                bytes.len()
            )?;
            stream.write_all(&bytes)?;
        }
        Ok(())
    });
    let loaded = Store::open(dir.path().into(), origin.clone(), key)?.attach(empty(), true);
    ensure!(loaded.errors.is_empty(), "{:?}", loaded.errors);
    let installed = loaded.store.unwrap().run(Change::Install(caesar), &[])?;
    assert_eq!(installed.books[0].meta.title, "De bello Gallico");
    server.join().unwrap()?;
    let offline = Store::open(dir.path().into(), origin, key)?.attach(empty(), false);
    assert_eq!(offline.books[0].key, installed.books[0].key);
    assert_eq!(
        offline.store.unwrap().index.resources.len(),
        expected.resources.len()
    );
    Ok(())
}

#[test]
fn independent_classics_references_are_searchable() -> Result<()> {
    let load = |name: &str| Package::load(Path::new(&format!("data/library/{name}.losbook")));
    let greek = load("mid")?;
    for spelling in ["ἀνάβασις", "αναβασις", "Ἀνάβασις"] {
        assert!(
            greek
                .entries
                .lookup(spelling)
                .iter()
                .any(|m| m.definition.contains("going up"))
        );
    }
    let latin = load("lewis")?;
    assert!(
        latin
            .entries
            .lookup("amō")
            .iter()
            .any(|m| m.definition.contains("to love"))
    );
    let grammar = load("smyth")?;
    assert_eq!(grammar.topics.len(), 3261);
    assert_eq!(grammar.topics[0].label, "§1");
    assert!(grammar.topics[0].body.contains("ἄλφα"));
    assert!(grammar.topics.iter().any(|t| t.label == "§3048"));
    Ok(())
}

#[test]
fn classical_translations_cover_the_source_in_order() -> Result<()> {
    for (name, translation) in [
        ("xen", "anabasisEN"),
        ("apology", "apologyEN"),
        ("crito", "critoEN"),
        ("ody", "odysseyEN"),
        ("iliad", "iliadEN"),
        ("aeneid", "aeneidEN"),
        ("eclogues", "ecloguesEN"),
    ] {
        let load = |name: &str| Package::load(Path::new(&format!("data/library/{name}.losbook")));
        let source = load(name)?;
        let en = load(translation)?;
        assert_eq!(en.meta.translated_from.as_ref(), Some(&source.meta.id));
        assert_eq!(source.meta.work, en.meta.work);
        assert_eq!(source.meta.scheme, en.meta.scheme);
        assert!(
            en.anchors
                .iter()
                .flatten()
                .eq(&source.volume.unwrap().sections),
            "{name}"
        );
    }
    Ok(())
}
