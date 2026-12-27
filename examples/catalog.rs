// SPDX-License-Identifier: MPL-2.0
//! Offline release tool. The private signing seed must stay outside the public directory.
use anyhow::Result;
use ed25519_dalek::SigningKey;
use std::{fs, io::Write, path::Path};
fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [cmd, secret, public] if cmd == "keygen" => {
            let mut bytes = [0; 32];
            getrandom::fill(&mut bytes).expect("OS random seed");
            let mut options = fs::OpenOptions::new();
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            options
                .write(true)
                .create_new(true)
                .open(secret)?
                .write_all(&bytes)?;
            fs::File::create_new(public)?
                .write_all(SigningKey::from_bytes(&bytes).verifying_key().as_bytes())?;
        }
        [cmd, source] if cmd == "check" => {
            languageos::repository::check_edition(Path::new(source))?;
            println!("Edition passed the desktop package checks");
        }
        [cmd, source, base, out, secret] if cmd == "candidate" => {
            let key = SigningKey::from_bytes(fs::read(secret)?.as_slice().try_into()?);
            languageos::repository::prepare_candidate(
                Path::new(source),
                Path::new(base),
                Path::new(out),
                &key,
            )?;
        }
        [cmd, source, out, revision, secret] if cmd == "build" => {
            let key = SigningKey::from_bytes(fs::read(secret)?.as_slice().try_into()?);
            languageos::repository::publish(
                Path::new(source),
                Path::new(out),
                revision.parse()?,
                &key,
            )?;
            println!("Published {out}/catalog.json");
        }
        _ => anyhow::bail!(
            "catalog keygen PRIVATE PUBLIC | catalog check FOLDER | catalog candidate FOLDER BASE OUT PRIVATE | catalog build SOURCE OUTPUT REVISION PRIVATE"
        ),
    }
    Ok(())
}
