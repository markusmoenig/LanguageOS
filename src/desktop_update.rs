// SPDX-License-Identifier: MPL-2.0
use anyhow::Result;
use winit::window::Window;
const TITLE: &str = concat!("LanguageOS v", env!("CARGO_PKG_VERSION"));
use languageos::{
    Desk,
    updates::{self, Update},
};
use std::{
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

enum Work {
    Checked(Option<Update>),
    #[cfg(feature = "portable")]
    Staged(Vec<u8>),
}

pub struct Updater {
    job: Option<JoinHandle<Result<Work>>>,
    manual: bool,
    next: Option<Instant>,
    #[cfg(feature = "portable")]
    pending: Option<Vec<u8>>,
    #[cfg(feature = "portable")]
    started: Option<std::time::SystemTime>,
}

impl Updater {
    pub fn new() -> Self {
        Self {
            job: None,
            manual: false,
            next: cfg!(feature = "portable").then(|| Instant::now() + Duration::from_secs(4)),
            #[cfg(feature = "portable")]
            pending: None,
            #[cfg(feature = "portable")]
            started: std::env::current_exe()
                .and_then(std::fs::metadata)
                .and_then(|m| m.modified())
                .ok(),
        }
    }
    pub fn check(&mut self, desk: &mut Desk, window: &Window) {
        let lang = desk.session.lang;
        #[cfg(feature = "portable")]
        if self.pending.is_some() {
            desk.message(
                [
                    "Update ready. Quit and reopen LanguageOS.",
                    "Update bereit. LanguageOS neu starten.",
                    "Renovātiō parāta est. LanguageOS iterum aperī.",
                ][lang]
                    .into(),
            );
            return;
        }
        if self.job.is_some() {
            self.manual = true;
            return;
        }
        window.set_title(&format!(
            "{TITLE} — {}",
            [
                "Checking for updates…",
                "Suche nach Updates…",
                "Novam versiōnem quaerō…"
            ][lang]
        ));
        self.start(true);
    }
    fn start(&mut self, manual: bool) {
        self.manual = manual;
        self.next =
            cfg!(feature = "portable").then(|| Instant::now() + Duration::from_secs(12 * 3600));
        self.job = Some(thread::spawn(|| Ok(Work::Checked(updates::check()?))));
    }
    pub fn poll(&mut self, desk: &mut Desk, window: &Window) -> Option<Instant> {
        let now = Instant::now();
        if self.job.is_none() && self.next.is_some_and(|at| at <= now) {
            self.start(false)
        }
        if self.job.as_ref().is_some_and(|job| job.is_finished()) && desk.editor.is_none() {
            let result = self
                .job
                .take()
                .unwrap()
                .join()
                .map_err(|_| anyhow::anyhow!("Update worker stopped"))
                .and_then(|v| v);
            let lang = desk.session.lang;
            window.set_title(TITLE);
            window.request_redraw();
            match result {
                Err(e) => {
                    eprintln!("LanguageOS update: {e:#}");
                    if self.manual {
                        desk.message(
                            [
                                "Update failed. Try again later.",
                                "Update fehlgeschlagen. Später erneut versuchen.",
                                "Renovātiō dēfēcit. Posteā iterum temptā.",
                            ][lang]
                                .into(),
                        );
                    }
                }
                Ok(Work::Checked(None)) if self.manual => desk.message(
                    [
                        "No newer release available.",
                        "Keine neuere Version verfügbar.",
                        "Nūlla versiō recentior est.",
                    ][lang]
                        .into(),
                ),
                Ok(Work::Checked(None)) => (),
                Ok(Work::Checked(Some(update))) => self.offer(desk, update, window),
                #[cfg(feature = "portable")]
                Ok(Work::Staged(bytes)) => {
                    self.pending = Some(bytes);
                    self.next = None;
                    desk.message(
                        [
                            "Update verified. Quit and reopen to finish.",
                            "Update geprüft. Zum Abschluss neu starten.",
                            "Renovātiō probāta. Iterum aperī.",
                        ][lang]
                            .into(),
                    );
                }
            }
        }
        if self.job.is_some() {
            Some(now + Duration::from_millis(if desk.editor.is_some() { 500 } else { 150 }))
        } else {
            self.next
        }
    }
    fn offer(&mut self, desk: &mut Desk, update: Update, _window: &Window) {
        let lang = desk.session.lang;
        #[cfg(not(feature = "portable"))]
        desk.message(format!(
            "LanguageOS {} · {}",
            update.version,
            [
                "Update your source checkout.",
                "Quelltext aktualisieren.",
                "Fontem renovā."
            ][lang]
        ));
        #[cfg(feature = "portable")]
        {
            let prompt = [
                "Download this release and install it when you quit?",
                "Diese Version laden und beim Beenden installieren?",
                "Hanc versiōnem dēpōnam et in exitū īnstituam?",
            ][lang];
            if rfd::MessageDialog::new()
                .set_title(format!("LanguageOS {}", update.version))
                .set_description(prompt)
                .set_buttons(rfd::MessageButtons::YesNo)
                .show()
                == rfd::MessageDialogResult::Yes
            {
                _window.set_title(&format!(
                    "{TITLE} — {}",
                    [
                        "Downloading update…",
                        "Update wird geladen…",
                        "Novam versiōnem dēpōnō…"
                    ][lang]
                ));
                self.manual = true;
                self.job = Some(thread::spawn(move || Ok(Work::Staged(update.download()?))));
            }
        }
    }

    // Keep verified bytes in memory until a clean, saved exit. Never execute a file from a download directory.
    #[cfg(feature = "portable")]
    pub fn finish(&mut self) -> Result<()> {
        if let Some(bytes) = self.pending.take() {
            install(
                &bytes,
                self.started
                    .context("Could not identify the running version")?,
            )?;
        }
        Ok(())
    }
}

#[cfg(feature = "portable")]
use anyhow::Context;

#[cfg(feature = "portable")]
fn install(bytes: &[u8], started: std::time::SystemTime) -> Result<()> {
    use std::{fs, io::Write};
    let exe = std::env::current_exe()?.canonicalize()?;
    anyhow::ensure!(
        !exe.ancestors()
            .any(|p| p.extension().is_some_and(|e| e == "app")),
        "Use the bundle's own updater"
    );
    let dir = exe.parent().context("Missing application directory")?;
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join(".languageos-update.lock"))?;
    lock.try_lock()?;
    anyhow::ensure!(
        exe.metadata()?.modified()? == started,
        "Another instance changed the installed version."
    );
    let mut staged = tempfile::NamedTempFile::new_in(dir)?;
    staged.write_all(bytes)?;
    staged.as_file().sync_all()?;
    let staged = staged.into_temp_path();
    let previous = dir.join(format!(
        "{}.previous",
        exe.file_name().unwrap().to_string_lossy()
    ));
    let saved = tempfile::NamedTempFile::new_in(dir)?.into_temp_path();
    fs::copy(&exe, &saved)?;
    saved.persist(&previous)?;
    if let Err(error) = self_replace::self_replace(&staged) {
        // On Windows the running image can already have been moved aside.
        if !exe.try_exists()? {
            fs::rename(&previous, &exe).context("Failed to restore the previous executable")?;
        }
        return Err(error.into());
    }
    Ok(())
}

#[cfg(all(test, feature = "portable"))]
mod tests {
    use super::*;
    use std::{env, fs, process::Command};
    #[test]
    fn replace_only_a_disposable_copy() {
        const CHILD: &str = "LOS_TEST_DISPOSABLE";
        let exe = env::current_exe().unwrap();
        let payload = b"verified replacement test fixture";
        if let Some(sandbox) = env::var_os(CHILD) {
            // current_exe may omit the verbatim path prefix on Windows.
            assert_eq!(
                exe.parent().unwrap().canonicalize().unwrap(),
                std::path::Path::new(&sandbox)
            );
            assert_eq!(exe.file_stem().unwrap(), "disposable");
            let modified = exe.metadata().unwrap().modified().unwrap();
            assert!(install(payload, modified + Duration::from_secs(1)).is_err());
            install(payload, modified).unwrap();
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let name = format!("disposable{}", env::consts::EXE_SUFFIX);
        let copy = root.join(&name);
        fs::copy(&exe, &copy).unwrap();
        let status = Command::new(&copy)
            .args([
                "--exact",
                "desktop_update::tests::replace_only_a_disposable_copy",
            ])
            .env(CHILD, &root)
            .status()
            .unwrap();
        assert!(status.success());
        assert_eq!(fs::read(&copy).unwrap(), payload);
        assert_eq!(
            fs::read(root.join(format!("{name}.previous"))).unwrap(),
            fs::read(exe).unwrap()
        );
    }
}
