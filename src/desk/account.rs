// SPDX-License-Identifier: MPL-2.0
//! Short-lived, submission-only credentials. Never serialize them into a Desk.
use super::*;
use anyhow::{Result, ensure};
use serde_json::Value;
use std::{
    thread,
    time::{Duration, Instant},
};
const ORIGIN: &str = "https://languageos.org";

#[derive(Default)]
pub(crate) struct Account {
    pub name: Option<String>,
    pub code: Option<String>,
    secret: String,
    next: Option<Instant>,
    task: Option<thread::JoinHandle<Result<Response>>>,
    pub notice: String,
    submitting: Option<String>,
}
enum Response {
    Started(String, bool),
    Status(Option<String>),
    Submitted(String),
    Expired,
}
impl Account {
    pub fn busy(&self) -> bool {
        self.task.is_some()
    }
    pub fn connecting(&self) -> bool {
        self.name.is_none() && !self.secret.is_empty()
    }
    fn start(&mut self, signup: bool) {
        if !self.secret.is_empty() {
            return;
        }
        let mut bytes = [0; 32];
        if getrandom::fill(&mut bytes).is_err() {
            self.notice = "Cannot start a secure sign-in.".into();
            return;
        }
        self.secret = bytes.iter().map(|b| format!("{b:02x}")).collect();
        self.notice.clear();
        self.request("start", Some(vec![]), signup);
    }
    fn request(&mut self, path: &'static str, body: Option<Vec<u8>>, signup: bool) {
        let secret = self.secret.clone();
        self.next = None;
        self.task = Some(thread::spawn(move || {
            let client = ureq::Agent::config_builder()
                .timeout_global(Some(Duration::from_secs(45)))
                .max_redirects(0)
                .http_status_as_error(false)
                .build()
                .new_agent();
            let url = format!("{ORIGIN}/api/desk/{path}");
            let bearer = format!("Bearer {secret}");
            let mut result = if let Some(body) = body {
                client
                    .post(url)
                    .header("Origin", ORIGIN)
                    .header("Authorization", bearer)
                    .header("Content-Type", "application/json")
                    .send(body)
            } else {
                client.get(url).header("Authorization", bearer).call()
            }
            .map_err(|_| anyhow::anyhow!("Cannot reach LanguageOS. Check your connection."))?;
            if result.status() == 401 {
                return Ok(Response::Expired);
            }
            let data: Value =
                serde_json::from_reader(result.body_mut().with_config().limit(8192).reader())?;
            ensure!(
                result.status().is_success(),
                "{}",
                data["error"].as_str().unwrap_or("Request failed.")
            );
            let field = |key: &str| {
                data[key]
                    .as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| anyhow::anyhow!("Invalid Desk reply."))
            };
            Ok(match path {
                "start" => Response::Started(field("code")?, signup),
                "status" => Response::Status(data["name"].as_str().map(str::to_owned)),
                "submit" => Response::Submitted(field("id")?),
                _ => Response::Expired,
            })
        }));
    }
    fn end(&mut self) {
        if !self.secret.is_empty() {
            self.request("sign-out", Some(vec![]), false);
        }
        *self = Self::default();
    }
}
impl Desk {
    pub fn account_wait(&self) -> Option<Instant> {
        self.account.next.or_else(|| {
            self.account
                .busy()
                .then(|| Instant::now() + Duration::from_millis(150))
        })
    }
    pub fn poll_account(&mut self) -> bool {
        let a = &mut self.account;
        if a.next.is_some_and(|at| at <= Instant::now()) {
            a.request("status", None, false);
        }
        if !a.task.as_ref().is_some_and(|t| t.is_finished()) {
            return false;
        }
        let result = a
            .task
            .take()
            .unwrap()
            .join()
            .unwrap_or_else(|_| Err(anyhow::anyhow!("Account request failed.")));
        let edition = a.submitting.take();
        let current = edition
            .as_ref()
            .is_none_or(|id| self.form.as_ref().is_some_and(|f| f.book.meta.id == *id));
        match result {
            Ok(Response::Started(code, signup)) => {
                a.code = Some(code);
                a.next = Some(Instant::now() + Duration::from_secs(5));
                if !open_site(if signup {
                    "/contribute?desk=signup"
                } else {
                    "/contribute?desk=login"
                }) {
                    a.notice = "Open languageos.org/contribute?desk=login".into()
                }
            }
            Ok(Response::Status(name)) => {
                a.name = name;
                if a.name.is_some() {
                    a.code = None;
                    a.notice.clear();
                }
                a.next = Some(
                    Instant::now() + Duration::from_secs(if a.code.is_some() { 5 } else { 300 }),
                );
            }
            Ok(Response::Submitted(id)) => {
                a.next = Some(Instant::now() + Duration::from_secs(300));
                a.notice = format!("Submitted for review · {id}");
                if current && let Some(f) = &mut self.form {
                    f.error = a.notice.clone();
                    f.confirmed = false;
                    f.human = false;
                }
            }
            Ok(Response::Expired) => {
                *a = Account::default();
                a.notice = "Sign-in expired. Sign in again.".into();
                if current && let Some(f) = &mut self.form {
                    f.error = a.notice.clone();
                }
            }
            Err(e) => {
                if a.connecting() {
                    a.end();
                } else {
                    a.next = Some(Instant::now() + Duration::from_secs(60));
                }
                a.notice = e.to_string();
                if self.editor.is_none() && self.menu.is_none() && a.name.is_none() {
                    self.menu = Some(12);
                }
                if current && let Some(f) = &mut self.form {
                    f.error = a.notice.clone();
                }
            }
        }
        self.hits.clear();
        true
    }
    pub(super) fn account_action(&mut self, action: Action) {
        match action {
            Action::Login(signup) => self.account.start(signup),
            Action::Logout => self.account.end(),
            Action::Submissions => {
                if !open_site("/contribute#history") {
                    self.message("Open languageos.org/contribute to see your submissions.".into())
                }
            }
            Action::Submit => {
                let Some(f) = self.form.as_mut() else { return };
                let a = &mut self.account;
                if a.name.is_none() {
                    f.error = "Sign in from the Account menu to submit.".into();
                } else if a.busy() {
                    f.error = "Please wait for the current request.".into();
                } else {
                    match f.submission() {
                        Ok(bytes) => {
                            f.error = "Submitting for review…".into();
                            a.submitting = Some(f.book.meta.id.clone());
                            a.request("submit", Some(bytes), false);
                        }
                        Err(err) => f.error = err.to_string(),
                    }
                }
            }
            _ => {}
        }
    }
}
#[cfg(target_os = "ios")]
pub(super) fn open_site(path: &str) -> bool {
    crate::ipad::open_url(&format!("{ORIGIN}{path}"))
}
#[cfg(not(target_os = "ios"))]
pub(super) fn open_site(path: &str) -> bool {
    let url = format!("{ORIGIN}{path}");
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(windows)]
    let mut command = {
        let mut c = std::process::Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    };
    #[cfg(not(any(target_os = "macos", windows)))]
    let mut command = std::process::Command::new("xdg-open");
    if let Ok(mut process) = command.arg(url).spawn() {
        thread::spawn(move || {
            let _ = process.wait();
        });
        true
    } else {
        false
    }
}
