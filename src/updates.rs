// SPDX-License-Identifier: MPL-2.0
//! Desktop releases have their own signing key, independent of Library publishers.
use anyhow::{Context, Result, ensure};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    io::{Cursor, Read},
    path::Path,
    time::Duration,
};

pub const BASE: &str = "https://languageos.org/updates";
pub const TARGETS: [&str; 4] = ["macos-arm64", "macos-x64", "linux-x64", "windows-x64"];
const KEY: &[u8; 32] = include_bytes!("../data/updates.pub");
const MAX_ZIP: u64 = 96 * 1024 * 1024;
const MAX_BIN: u64 = 192 * 1024 * 1024;
const MAX_INDEX: u64 = 16384;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Signed {
    feed: Feed,
    signature: Vec<u8>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Feed {
    schema: u32,
    release: Option<Release>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Release {
    version: String,
    files: BTreeMap<String, Artifact>,
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Artifact {
    bytes: u64,
    sha256: String,
}
pub struct Update {
    pub version: Version,
    file: Artifact,
    platform: &'static str,
}

fn platform() -> Result<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => Ok("macos-arm64"),
        ("macos", "x86_64") => Ok("macos-x64"),
        ("linux", "x86_64") => Ok("linux-x64"),
        ("windows", "x86_64") => Ok("windows-x64"),
        _ => anyhow::bail!("No portable release for this platform"),
    }
}
fn stable(value: &str) -> Result<Version> {
    let v = Version::parse(value)?;
    ensure!(
        v.pre.is_empty() && v.build.is_empty() && v.to_string() == value,
        "Expected a stable version"
    );
    Ok(v)
}
fn select(
    bytes: &[u8],
    key: &VerifyingKey,
    current: &Version,
    target: &'static str,
) -> Result<Option<Update>> {
    ensure!(bytes.len() as u64 <= MAX_INDEX, "Update index too large");
    let signed: Signed = serde_json::from_slice(bytes)?;
    key.verify_strict(
        &serde_json::to_vec(&signed.feed)?,
        &Signature::from_slice(&signed.signature)?,
    )?;
    ensure!(signed.feed.schema == 1, "Unknown update feed");
    let Some(release) = signed.feed.release else {
        return Ok(None);
    };
    let version = stable(&release.version)?;
    ensure!(
        release.files.len() == TARGETS.len()
            && TARGETS.iter().all(|t| release.files.contains_key(*t)),
        "Incomplete platform set"
    );
    let file = release.files.get(target).context("Missing update")?.clone();
    ensure!(
        (1..=MAX_ZIP).contains(&file.bytes)
            && file.sha256.len() == 64
            && file.sha256.bytes().all(|b| b.is_ascii_hexdigit()),
        "Invalid update metadata"
    );
    Ok((version > *current).then_some(Update {
        version,
        file,
        platform: target,
    }))
}

fn fetch(path: &str, limit: u64, redirects: u32) -> Result<Vec<u8>> {
    let agent = ureq::Agent::config_builder()
        .https_only(true)
        .max_redirects(redirects)
        .timeout_global(Some(Duration::from_secs(if redirects == 0 {
            15
        } else {
            180
        })))
        .build()
        .new_agent();
    let mut res = agent.get(format!("{BASE}/{path}")).call()?;
    ensure!(res.status() == 200, "Update unavailable");
    let mut buf = Vec::new();
    res.body_mut()
        .as_reader()
        .take(limit + 1)
        .read_to_end(&mut buf)?;
    ensure!(buf.len() as u64 <= limit, "Update exceeds size limit");
    Ok(buf)
}

pub fn check() -> Result<Option<Update>> {
    let target = platform()?;
    select(
        &fetch("stable.json", MAX_INDEX, 0)?,
        &VerifyingKey::from_bytes(KEY)?,
        &Version::parse(env!("CARGO_PKG_VERSION"))?,
        target,
    )
}

fn unpack(data: &[u8], target: &str) -> Result<Vec<u8>> {
    // Never extract a path supplied by the archive.
    let binary = if target == "windows-x64" {
        "languageos.exe"
    } else {
        "languageos"
    };
    let mut zip = zip::ZipArchive::new(Cursor::new(data))?;
    ensure!(
        zip.len() == 4 && !zip.has_overlapping_files()?,
        "Invalid desktop archive"
    );
    for name in ["LICENSE", "SOURCE.txt", "Gentium-OFL.txt"] {
        let item = zip.by_name(name)?;
        ensure!(
            item.is_file() && !item.is_symlink() && item.size() > 0 && item.size() < 1024 * 1024,
            "Invalid release notice"
        );
    }
    let item = zip.by_name(binary)?;
    let size = item.size();
    ensure!(
        item.is_file() && !item.is_symlink() && (1..=MAX_BIN).contains(&size),
        "Invalid desktop executable"
    );
    let mut out = Vec::new();
    item.take(MAX_BIN + 1).read_to_end(&mut out)?;
    ensure!(out.len() as u64 == size, "Invalid executable size");
    Ok(out)
}

impl Update {
    pub fn path(&self) -> String {
        format!("v{}/LanguageOS-{}.zip", self.version, self.platform)
    }
    fn verified_binary(&self, data: &[u8]) -> Result<Vec<u8>> {
        ensure!(
            data.len() as u64 == self.file.bytes
                && crate::repository::digest(data) == self.file.sha256,
            "Desktop download did not match the signed release"
        );
        unpack(data, self.platform)
    }
    pub fn download(&self) -> Result<Vec<u8>> {
        self.verified_binary(&fetch(&self.path(), self.file.bytes, 5)?)
    }
}

// Review the exact candidate bytes without loading the offline signing key.
pub struct Candidates {
    release: Release,
    pub revision: String,
}

impl Candidates {
    pub fn read(dir: &Path) -> Result<Self> {
        let mut revision = None;
        let version = stable(env!("CARGO_PKG_VERSION"))?.to_string();
        let mut files = BTreeMap::new();
        for target in TARGETS {
            let path = dir.join(format!("LanguageOS-{target}.zip"));
            ensure!(path.metadata()?.len() <= MAX_ZIP, "Oversized archive");
            let data = std::fs::read(&path)?;
            unpack(&data, target).with_context(|| path.display().to_string())?;
            let mut zip = zip::ZipArchive::new(Cursor::new(&data))?;
            let mut source = String::new();
            zip.by_name("SOURCE.txt")?.read_to_string(&mut source)?;
            let mut lines = source.lines();
            ensure!(
                lines.next() == Some(format!("LanguageOS {version} {target}").as_str()),
                "Wrong release version or target for {target}"
            );
            let commit = lines
                .next()
                .and_then(|s| {
                    s.strip_prefix(
                        "Source (MPL 2.0) https://github.com/markusmoenig/LanguageOS/tree/",
                    )
                })
                .context("Missing release source")?;
            ensure!(
                commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit()),
                "Invalid source revision"
            );
            ensure!(
                revision.get_or_insert_with(|| commit.to_owned()) == commit,
                "Mixed source revisions at {target}"
            );
            files.insert(
                target.to_owned(),
                Artifact {
                    bytes: data.len() as u64,
                    sha256: crate::repository::digest(&data),
                },
            );
        }
        Ok(Self {
            release: Release { version, files },
            revision: revision.context("Missing revision")?,
        })
    }

    pub fn sign(self, key: &SigningKey, previous: &[u8]) -> Result<Vec<u8>> {
        ensure!(
            key.verifying_key().as_bytes() == KEY,
            "Wrong desktop signing key"
        );
        if let Some(last) = select(
            previous,
            &key.verifying_key(),
            &Version::new(0, 0, 0),
            TARGETS[0],
        )? {
            ensure!(
                stable(&self.release.version)? > last.version,
                "Bump the version before publishing another update"
            );
        }
        let feed = Feed {
            schema: 1,
            release: Some(self.release),
        };
        let signature = key.sign(&serde_json::to_vec(&feed)?).to_bytes().to_vec();
        let bytes = serde_json::to_vec_pretty(&Signed { feed, signature })?;
        select(
            &bytes,
            &key.verifying_key(),
            &Version::new(0, 0, 0),
            TARGETS[0],
        )?;
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    fn fixture(target: &str, extra: bool) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let binary = if target == "windows-x64" {
            "languageos.exe"
        } else {
            "languageos"
        };
        for name in [binary, "SOURCE.txt", "LICENSE", "Gentium-OFL.txt"] {
            zip.start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(b"fixture").unwrap();
        }
        if extra {
            zip.start_file("../extra", zip::write::SimpleFileOptions::default())
                .unwrap();
        }
        zip.finish().unwrap().into_inner()
    }
    #[test]
    fn signed_manifest_and_portable_archives() {
        let mut seed = [0; 32];
        getrandom::fill(&mut seed).unwrap();
        let key = SigningKey::from_bytes(&seed);
        let public = key.verifying_key();
        let mut files = BTreeMap::new();
        for target in TARGETS {
            let data = fixture(target, false);
            files.insert(
                target.to_owned(),
                Artifact {
                    bytes: data.len() as u64,
                    sha256: crate::repository::digest(&data),
                },
            );
            assert!(unpack(&fixture(target, true), target).is_err());
        }
        let feed = Feed {
            schema: 1,
            release: Some(Release {
                version: "1.2.0".into(),
                files,
            }),
        };
        let signature = key
            .sign(&serde_json::to_vec(&feed).unwrap())
            .to_bytes()
            .to_vec();
        let mut signed = Signed { feed, signature };
        let data = serde_json::to_vec(&signed).unwrap();
        for target in TARGETS {
            let next = select(&data, &public, &Version::new(1, 1, 0), target)
                .unwrap()
                .unwrap();
            assert_eq!(next.path(), format!("v1.2.0/LanguageOS-{target}.zip"));
            let mut archive = fixture(target, false);
            assert_eq!(next.verified_binary(&archive).unwrap(), b"fixture");
            archive[0] ^= 1;
            assert!(next.verified_binary(&archive).is_err());
            assert!(
                select(&data, &public, &Version::new(1, 2, 0), target)
                    .unwrap()
                    .is_none()
            );
            assert!(
                select(&data, &public, &Version::new(1, 3, 0), target)
                    .unwrap()
                    .is_none()
            );
        }
        signed.feed.release.as_mut().unwrap().version = "9.0.0".into();
        assert!(
            select(
                &serde_json::to_vec(&signed).unwrap(),
                &public,
                &Version::new(1, 0, 0),
                TARGETS[0]
            )
            .is_err()
        );
        assert!(
            select(
                &data,
                &VerifyingKey::from_bytes(KEY).unwrap(),
                &Version::new(0, 1, 0),
                TARGETS[0]
            )
            .is_err()
        );
    }
    #[test]
    fn published_feed_has_a_valid_desktop_signature() {
        select(
            include_bytes!("../docs/updates/stable.json"),
            &VerifyingKey::from_bytes(KEY).unwrap(),
            &Version::new(0, 0, 0),
            TARGETS[0],
        )
        .unwrap();
    }
}
