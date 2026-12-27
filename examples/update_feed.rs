// SPDX-License-Identifier: MPL-2.0
use anyhow::{Context, Result};
use ed25519_dalek::SigningKey;
use std::{fs, path::Path};
fn main() -> Result<()> {
    let dir = std::env::args_os()
        .nth(1)
        .context("Specify the directory containing all four release ZIPs")?;
    let key = SigningKey::from_bytes(fs::read(".local/updates.key")?.as_slice().try_into()?);
    let output = Path::new("docs/updates/stable.json");
    let folder = if dir == "--initialize" {
        anyhow::ensure!(!output.exists(), "Feed already initialized");
        None
    } else {
        Some(Path::new(&dir))
    };
    let bytes = languageos::updates::sign(&key, folder)?;
    fs::write(output, bytes)?;
    Ok(())
}
