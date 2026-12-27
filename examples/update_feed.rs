// SPDX-License-Identifier: MPL-2.0
use anyhow::{Context, Result, ensure};
use ed25519_dalek::SigningKey;
use languageos::updates;
use std::{fs, path::Path};

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let mode = args
        .next()
        .context("Expected --check DIR, --sign DIR REVISION or --check-live")?;
    if mode == "--check-live" {
        match updates::check()? {
            Some(update) => println!("Available at {}/{}", updates::BASE, update.path()),
            None => println!("Verified the live feed. No newer release."),
        }
        return Ok(());
    }
    let dir = args
        .next()
        .context("Specify the directory containing all four release ZIPs")?;
    let candidates = updates::Candidates::read(Path::new(&dir))?;
    println!(
        "Checked four LanguageOS {} archives from {}",
        env!("CARGO_PKG_VERSION"),
        candidates.revision
    );
    if mode == "--check" {
        return Ok(());
    }
    ensure!(
        mode == "--sign"
            && args.next().as_deref() == Some(candidates.revision.as_ref())
            && args.next().is_none(),
        "Signing requires --sign DIR and the exact release commit SHA"
    );
    let output = Path::new("docs/updates/stable.json");
    let key = SigningKey::from_bytes(fs::read(".local/updates.key")?.as_slice().try_into()?);
    let bytes = candidates.sign(&key, &fs::read(output)?)?;
    fs::write(output, bytes)?;
    Ok(())
}
