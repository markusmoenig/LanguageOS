// SPDX-License-Identifier: MPL-2.0
//! Public, signed Library snapshots and atomic local installation.
mod archive;
mod store;
use crate::packages::{Distribution, Metadata, Package};
use anyhow::{Context, Result, ensure};
pub(crate) use archive::{Files, folder};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};
pub use store::home;
pub(crate) use store::{Change, Store};

const INDEX_LIMIT: u64 = 8 * 1024 * 1024;
const ARCHIVE_LIMIT: u64 = 64 * 1024 * 1024;

pub(crate) fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
pub(crate) fn read_limited(input: impl Read, max: u64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    input.take(max + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= max, "Size limit exceeded");
    Ok(bytes)
}
pub(crate) fn atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().context("No parent directory")?;
    fs::create_dir_all(parent)?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Release {
    pub meta: Metadata,
    pub bytes: u64,
    pub sha256: String,
    pub preview: String,
}
impl Release {
    fn path(&self) -> String {
        format!("packages/{}.losbook.zip", self.sha256)
    }
    fn validate(&self) -> Result<()> {
        self.meta.validate(true)?;
        ensure!(
            self.meta.distribution == Distribution::Community,
            "Only community releases can be published here"
        );
        ensure!(
            (1..=ARCHIVE_LIMIT).contains(&self.bytes)
                && self.sha256.len() == 64
                && self.sha256.bytes().all(|b| b.is_ascii_hexdigit()),
            "Invalid release digest or size"
        );
        Ok(())
    }
    fn open(&self, data: &[u8]) -> Result<Package> {
        self.validate()?;
        ensure!(
            self.bytes == data.len() as u64 && digest(data) == self.sha256,
            "Archive length or SHA-256 mismatch for {}",
            self.meta.title
        );
        let book = archive::unpack(data)?;
        ensure!(
            serde_json::to_vec(&book.meta)? == serde_json::to_vec(&self.meta)?,
            "Archive manifest does not match catalog"
        );
        Ok(book)
    }
    pub fn newer_than(&self, other: &Self) -> bool {
        Version::parse(&self.meta.version).ok() > Version::parse(&other.meta.version).ok()
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Index {
    pub schema: u32,
    pub revision: u64,
    pub resources: Vec<Release>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Signed {
    catalog: Index,
    signature: Vec<u8>,
}
impl Index {
    fn verify(bytes: &[u8], key: &VerifyingKey) -> Result<Self> {
        let Signed { catalog, signature } = serde_json::from_slice(bytes)?;
        key.verify_strict(
            &serde_json::to_vec(&catalog)?,
            &Signature::from_slice(&signature)?,
        )
        .context("Invalid catalog signature")?;
        ensure!(
            catalog.schema == 1 && catalog.revision > 0,
            "Unsupported catalog"
        );
        let mut ids = HashSet::new();
        for item in &catalog.resources {
            item.validate()?;
            ensure!(
                ids.insert(&item.meta.id),
                "Duplicate edition {}",
                item.meta.id
            );
        }
        Ok(catalog)
    }
}

/// Validate a proposed edition using the public archive reader before signing.
pub fn check_edition(dir: &Path) -> Result<()> {
    let bytes = archive::pack(dir)?;
    ensure!(bytes.len() as u64 <= ARCHIVE_LIMIT, "Archive too large");
    let package = archive::unpack(&bytes)?;
    package.meta.validate(true)?;
    ensure!(
        package.meta.distribution == Distribution::Community,
        "Only community releases can be published here"
    );
    Ok(())
}

fn release(book: Package, bytes: &[u8]) -> Release {
    Release {
        bytes: bytes.len() as u64,
        sha256: digest(bytes),
        preview: book
            .visible(0..book.text.len())
            .split_whitespace()
            .take(261)
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(260)
            .collect(),
        meta: book.meta,
    }
}

pub fn publish(source: &Path, out: &Path, revision: u64, key: &SigningKey) -> Result<()> {
    let mut resources = vec![];
    for entry in fs::read_dir(source)? {
        let dir = entry?.path();
        if !dir.extension().is_some_and(|ext| ext == "losbook") {
            continue;
        }
        let bytes = archive::pack(&dir).with_context(|| dir.display().to_string())?;
        let book = archive::unpack(&bytes)?;
        let item = release(book, &bytes);
        item.validate()?;
        atomic(&out.join(item.path()), &bytes)?;
        resources.push(item);
    }
    ensure!(!resources.is_empty(), "No resources found");
    sign_index(resources, out, revision, key)
}

/// Prepare one editorial change against the actual live, signed catalog.
/// Never mix working-tree editions into an approval.
pub fn prepare_candidate(source: &Path, base: &Path, out: &Path, key: &SigningKey) -> Result<()> {
    let baseline = read_limited(fs::File::open(base)?, INDEX_LIMIT)?;
    let current = Index::verify(&baseline, &key.verifying_key())?;
    let revision = current
        .revision
        .checked_add(1)
        .context("Catalog revision limit")?;
    let bytes = archive::pack(source)?;
    let book = archive::unpack(&bytes)?;
    let item = release(book, &bytes);
    item.validate()?;
    let mut resources = current.resources.clone();
    resources.retain(|r| r.meta.id != item.meta.id);
    atomic(&out.join(item.path()), &bytes)?;
    resources.push(item);
    atomic(&out.join("catalog.json"), &baseline)?;
    sign_index(resources, out, revision, key)
}

fn sign_index(
    mut resources: Vec<Release>,
    out: &Path,
    revision: u64,
    key: &SigningKey,
) -> Result<()> {
    resources.sort_by(|a, b| {
        a.meta
            .title
            .cmp(&b.meta.title)
            .then(a.meta.id.cmp(&b.meta.id))
    });
    let catalog = Index {
        schema: 1,
        revision,
        resources,
    };
    let signature = key.sign(&serde_json::to_vec(&catalog)?).to_bytes().to_vec();
    let bytes = serde_json::to_vec_pretty(&Signed { catalog, signature })?;
    ensure!(bytes.len() as u64 <= INDEX_LIMIT, "Catalog too large");
    let next = Index::verify(&bytes, &key.verifying_key())?;
    let root = out.join("catalog.json");
    if root.try_exists()? {
        let old = Index::verify(&fs::read(&root)?, &key.verifying_key())?;
        next.check_after(&old)?;
    }
    let all = next
        .resources
        .iter()
        .map(|r| (r.meta.id.clone(), r.clone()))
        .collect();
    store::check_graph(&all)?;
    atomic(&root, &bytes)
}

impl Index {
    fn check_after(&self, old: &Self) -> Result<()> {
        ensure!(self.revision >= old.revision, "Stale catalog revision");
        if self.revision == old.revision {
            ensure!(
                serde_json::to_vec(self)? == serde_json::to_vec(old)?,
                "Reused catalog revision"
            );
        }
        for r in &self.resources {
            if let Some(previous) = old.resources.iter().find(|p| p.meta.id == r.meta.id) {
                ensure!(
                    (r.sha256 == previous.sha256 || r.newer_than(previous))
                        && r.meta.kind == previous.meta.kind
                        && r.meta.work == previous.meta.work,
                    "Keep the work and type stable and increase the version of {}",
                    r.meta.title
                );
            }
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) fn sample(root: &Path) -> crate::Catalog {
    let key = VerifyingKey::from_bytes(include_bytes!("../data/catalog.pub")).unwrap();
    let store = Store::open(root.into(), "data/catalog".to_string(), key).unwrap();
    store.attach(crate::Catalog::scan(&[], &[]), true)
}

#[cfg(test)]
mod tests;
