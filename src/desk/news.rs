// SPDX-License-Identifier: MPL-2.0
//! The website and the offline Desk ship the same editorial feed.
// Only fixed website destinations or Library IDs can be activated.
use super::*;
use anyhow::{Result, ensure};
use std::{path::PathBuf, thread, time::Duration};

const BUNDLED: &[u8] = include_bytes!("../../docs/news.json");
const LIMIT: u64 = 128 * 1024;

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Link {
    Editor,
    Download,
}

#[derive(Deserialize, PartialEq)]
pub(crate) struct Edition {
    pub language: String,
    pub id: String,
    pub title: String,
}

#[derive(Deserialize, PartialEq)]
pub(crate) struct Post {
    pub date: String,
    pub category: String,
    pub title: String,
    pub body: String,
    pub action: Option<Link>,
    #[serde(default)]
    pub editions: Vec<Edition>,
}

fn parse(bytes: &[u8]) -> Result<Vec<Post>> {
    ensure!(bytes.len() <= LIMIT as usize, "News feed too large");
    let posts: Vec<Post> = serde_json::from_slice(bytes)?;
    let text =
        |s: &str, max| !s.trim().is_empty() && s.len() <= max && !s.chars().any(char::is_control);
    ensure!((1..=32).contains(&posts.len()), "Invalid news count");
    for p in &posts {
        ensure!(
            p.date.len() == 10
                && p.date
                    .bytes()
                    .enumerate()
                    .all(|(i, b)| if matches!(i, 4 | 7) {
                        b == b'-'
                    } else {
                        b.is_ascii_digit()
                    })
                && text(&p.category, 48)
                && text(&p.title, 240)
                && text(&p.body, 2048),
            "Invalid post"
        );
        for e in &p.editions {
            ensure!(
                text(&e.title, 256)
                    && text(&e.language, 100)
                    && text(&e.id, 160)
                    && e.id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b)),
                "Invalid news edition"
            );
        }
    }
    ensure!(
        posts.windows(2).all(|w| w[0].date >= w[1].date),
        "News out of order"
    );
    Ok(posts)
}

fn fetch(cache: Option<PathBuf>, current_date: String) -> Result<Vec<Post>> {
    let client = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .max_redirects(0)
        .build()
        .new_agent();
    let mut response = client.get("https://languageos.org/news.json").call()?;
    ensure!(response.status().is_success(), "News unavailable");
    let bytes = response
        .body_mut()
        .with_config()
        .limit(LIMIT)
        .read_to_vec()?;
    let posts = parse(&bytes)?;
    ensure!(posts[0].date >= current_date, "Outdated news");
    if let Some(path) = cache {
        let _ = crate::repository::atomic(&path, &bytes);
    }
    Ok(posts)
}

pub(crate) struct Bulletin {
    pub posts: Vec<Post>,
    pub expanded: Option<usize>,
    pub offline: bool,
    cache: Option<PathBuf>,
    job: Option<thread::JoinHandle<Result<Vec<Post>>>>,
}
impl Bulletin {
    pub(super) fn new(remote: bool) -> Self {
        let cache = remote
            .then(crate::repository::home)
            .flatten()
            .map(|d| d.join("news.json"));
        let mut posts = parse(BUNDLED).expect("validated website news");
        if let Some(path) = &cache
            && let Ok(file) = std::fs::File::open(path)
            && let Ok(data) = crate::repository::read_limited(file, LIMIT)
            && let Ok(saved) = parse(&data)
            && saved[0].date >= posts[0].date
        {
            posts = saved;
        }
        Self {
            posts,
            expanded: None,
            offline: false,
            cache,
            job: None,
        }
    }
    pub fn loading(&self) -> bool {
        self.job.is_some()
    }
    pub(super) fn refresh(&mut self) {
        if self.loading() {
            return;
        }
        let cache = self.cache.clone();
        let current_date = self.posts[0].date.clone();
        self.job = Some(thread::spawn(move || fetch(cache, current_date)));
    }
}
impl Desk {
    pub fn news_loading(&self) -> bool {
        self.news.loading()
    }
    pub fn news_ready(&self) -> bool {
        self.news.job.as_ref().is_some_and(|job| job.is_finished())
    }
    pub(super) fn poll_news(&mut self) {
        if !self.news_ready() {
            return;
        }
        match self.news.job.take().unwrap().join() {
            Ok(Ok(posts)) => {
                self.news.offline = false;
                if self.news.posts != posts {
                    self.news.posts = posts;
                    self.news.expanded = None;
                    for w in self.session.windows.iter_mut().filter(|w| w.kind == News) {
                        w.scroll = 0.;
                    }
                }
            }
            _ => self.news.offline = true,
        }
    }
    pub(crate) fn show_news(&mut self) {
        self.focus = false;
        self.picker = None;
        self.menu = None;
        self.active_slip = None;
        self.cancel_drag();
        if let Some(index) = self.session.windows.iter().position(|w| w.kind == News) {
            self.raise(index)
        } else {
            self.open(News, 0, None);
        }
        if self.session.store.as_ref().is_some_and(Store::remote) {
            self.news.refresh();
        }
        self.hits.clear();
    }
    pub(super) fn news_link(&mut self, index: usize, edition: Option<usize>) {
        let Some(p) = self.news.posts.get(index) else {
            return;
        };
        let path = if let Some(i) = edition {
            let Some(e) = p.editions.get(i) else { return };
            if let Some(item) = self
                .session
                .store
                .as_ref()
                .and_then(|store| store.index.resources.iter().find(|r| r.meta.id == e.id))
            {
                let page = Page {
                    listing: Some(e.id.clone()),
                    category: Some(item.meta.kind.section()),
                    ..Page::default()
                };
                self.browse();
                self.visit(page);
                return;
            }
            if let Some(doc) = self.session.installed_doc(&e.id) {
                self.browse();
                self.local_detail(doc);
                return;
            }
            format!("/library?edition={}", e.id)
        } else {
            match p.action {
                Some(Link::Editor) => "/editor".into(),
                Some(Link::Download) => "/download".into(),
                None => return,
            }
        };
        if !account::open_site(&path) {
            self.message(format!("https://languageos.org{path}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_failed_refresh_keeps_the_open_post_and_the_next_refresh_recovers() {
        let size = [1080., 740.];
        let mut d = Desk::new(size, Some(Desk::fresh(size, Catalog::scan(&[], &[]))));
        d.show_news();
        d.news.expanded = Some(0);
        d.news.job = Some(thread::spawn(|| parse(b"not a feed")));
        while !d.news_ready() {
            thread::yield_now();
        }
        d.poll_news();
        assert!(d.news.offline);
        assert_eq!(d.news.expanded, Some(0));
        assert!(d.news.posts == parse(BUNDLED).unwrap());
        d.news.job = Some(thread::spawn(|| {
            let mut posts = parse(BUNDLED)?;
            posts[0].title.push('!');
            Ok(posts)
        }));
        while !d.news_ready() {
            thread::yield_now();
        }
        d.poll_news();
        assert!(!d.news.offline);
        assert_eq!(d.news.expanded, None);
        assert!(d.news.posts[0].title.ends_with('!'));
    }

    #[test]
    fn reject_untrusted_news_targets_and_empty_or_oversized_feeds() {
        assert!(parse(BUNDLED).is_ok());
        assert!(parse(b"[]").is_err());
        assert!(parse(&vec![b' '; LIMIT as usize + 1]).is_err());
        let mut posts: serde_json::Value = serde_json::from_slice(BUNDLED).unwrap();
        posts[0]["action"] = "https://example.org".into();
        assert!(parse(&serde_json::to_vec(&posts).unwrap()).is_err());
        posts[0]["action"] = "editor".into();
        posts[0]["editions"][0]["id"] = "a&other=bad".into();
        assert!(parse(&serde_json::to_vec(&posts).unwrap()).is_err());
    }
}
