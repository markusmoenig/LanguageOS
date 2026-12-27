// SPDX-License-Identifier: MPL-2.0
//! The archive and the source directory feed exactly the same resource parser.
//! ZIP members never become filesystem paths.
use super::*;
use std::io::Cursor;
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

pub(crate) type Files = BTreeMap<String, String>;
const EXPANDED: u64 = 128 * 1024 * 1024;

fn add(files: &mut Files, name: &str, input: impl Read, left: &mut u64) -> Result<()> {
    ensure!(
        matches!(
            name,
            "manifest.json"
                | "sections.tsv"
                | "publication.json"
                | "styles.json"
                | "text.txt"
                | "passages.json"
                | "entries.tsv"
                | "forms.tsv"
                | "alignment.tsv"
                | "README.md"
                | "DICTLINE.GEN"
                | "EXTRA.GEN"
                | "INFLECTS.LAT"
                | "UNIQUES.LAT"
                | "LICENCE.txt"
                | "SHA256SUMS"
                | "topics.json"
        ),
        "Unexpected file {name}"
    );
    let data = read_limited(input, *left)?;
    *left -= data.len() as u64;
    let text = String::from_utf8(data)?;
    ensure!(
        !text.trim().is_empty() && !text.contains('\0'),
        "Invalid text in {name}"
    );
    ensure!(
        files.insert(name.to_owned(), text).is_none(),
        "Duplicate member {name}"
    );
    Ok(())
}

pub(crate) fn folder(dir: &Path) -> Result<Files> {
    let mut files = Files::new();
    let mut left = EXPANDED;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_name() == ".DS_Store" {
            continue;
        }
        ensure!(
            entry.file_type()?.is_file(),
            "Only regular files are allowed"
        );
        add(
            &mut files,
            entry.file_name().to_str().context("Invalid name")?,
            fs::File::open(entry.path())?,
            &mut left,
        )?;
    }
    Ok(files)
}

pub(super) fn unpack(bytes: &[u8]) -> Result<Package> {
    let mut zip = ZipArchive::new(Cursor::new(bytes))?;
    ensure!(
        (2..=8).contains(&zip.len()) && !zip.has_overlapping_files()?,
        "Invalid package layout"
    );
    let mut files = Files::new();
    let mut left = EXPANDED;
    for i in 0..zip.len() {
        let f = zip.by_index(i)?;
        ensure!(
            f.is_file() && !f.is_symlink() && f.size() <= left,
            "Invalid or oversized member"
        );
        let name = f.name().to_owned();
        add(&mut files, &name, f, &mut left)?;
    }
    Package::from_files(files)
}

pub(super) fn pack(dir: &Path) -> Result<Vec<u8>> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, text) in folder(dir)? {
        zip.start_file(
            name,
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated),
        )?;
        zip.write_all(text.as_bytes())?;
    }
    Ok(zip.finish()?.into_inner())
}
