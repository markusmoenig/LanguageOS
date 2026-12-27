// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::packages::Catalog;
use std::{env, time::Duration};

type Releases = BTreeMap<String, Release>;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Installed {
    active: Releases,
}

#[derive(Clone)]
pub(crate) struct Store {
    root: PathBuf,
    origin: String,
    key: VerifyingKey,
    pub index: Index,
    installed: Installed,
}

#[derive(Clone, Copy)]
pub(crate) enum Change {
    Refresh,
    Install(usize),
}

fn accepts(release: &Release, req: &VersionReq) -> bool {
    Version::parse(&release.meta.version).is_ok_and(|v| req.matches(&v))
}

// Validate the entire resulting graph, including users of an updated dependency.
pub(super) fn check_graph(all: &Releases) -> Result<()> {
    let mut pending = BTreeMap::new();
    let mut dependents: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut ready = vec![];
    for (id, r) in all {
        r.validate()?;
        ensure!(id == &r.meta.id, "Inconsistent edition ID");
        pending.insert(id.as_str(), r.meta.dependencies.len());
        if r.meta.dependencies.is_empty() {
            ready.push(id.as_str())
        }
        for dep in &r.meta.dependencies {
            let req = VersionReq::parse(&dep.requirement)?;
            ensure!(
                all.get(&dep.id).is_some_and(|v| accepts(v, &req)),
                "{} requires {} {}",
                r.meta.title,
                dep.id,
                req
            );
            dependents.entry(&dep.id).or_default().push(id);
        }
    }
    let mut count = 0;
    while let Some(id) = ready.pop() {
        count += 1;
        for next in dependents.get(id).into_iter().flatten() {
            let n = pending.get_mut(next).unwrap();
            *n -= 1;
            if *n == 0 {
                ready.push(next);
            }
        }
    }
    ensure!(count == all.len(), "Circular resource dependency");
    Ok(())
}

fn read_file(path: &Path, max: u64) -> Result<Vec<u8>> {
    let file = fs::File::open(path).with_context(|| path.display().to_string())?;
    ensure!(file.metadata()?.is_file(), "Expected a file");
    read_limited(file, max)
}

pub fn home() -> Option<PathBuf> {
    if let Some(path) = env::var_os("LANGUAGEOS_HOME") {
        return Some(path.into());
    }
    #[cfg(feature = "desktop")]
    if let Some(d) = directories::ProjectDirs::from("org", "LanguageOS", "LanguageOS") {
        return Some(d.data_local_dir().to_owned());
    }
    None
}

fn origin() -> String {
    env::var("LANGUAGEOS_CATALOG").unwrap_or_else(|_| {
        include_str!("../../data/library-origin.txt")
            .trim()
            .to_owned()
    })
}

impl Store {
    pub(crate) fn open(root: PathBuf, origin: String, key: VerifyingKey) -> Result<Self> {
        let path = root.join("installed.json");
        let installed: Installed = if path.try_exists()? {
            serde_json::from_slice(&fs::read(path)?)?
        } else {
            Installed::default()
        };
        check_graph(&installed.active)?;
        Ok(Self {
            root,
            origin,
            key,
            index: Index::default(),
            installed,
        })
    }
    pub fn configured() -> Result<Self> {
        let root = home()
            .context("Set LANGUAGEOS_HOME for this host")?
            .join("resources");
        let key = match env::var_os("LANGUAGEOS_CATALOG_KEY") {
            Some(file) => fs::read(file)?,
            None => include_bytes!("../../data/catalog.pub").to_vec(),
        };
        Self::open(
            root,
            origin(),
            VerifyingKey::from_bytes(key.as_slice().try_into()?)?,
        )
    }
    pub fn remote(&self) -> bool {
        self.origin.contains("://")
    }
    fn fetch(&self, name: &str, max: u64) -> Result<Vec<u8>> {
        if !self.remote() {
            return read_file(&Path::new(&self.origin).join(name), max);
        }
        let url = format!("{}/{}", self.origin.trim_end_matches('/'), name);
        let uri = url.parse::<ureq::http::Uri>()?;
        ensure!(
            uri.scheme_str() == Some("https")
                || (uri.scheme_str() == Some("http")
                    && matches!(uri.host(), Some("localhost" | "127.0.0.1" | "[::1]"))),
            "Catalog requires HTTPS or loopback HTTP"
        );
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(60)))
            .max_redirects(0)
            .build()
            .new_agent();
        let mut response = agent.get(url).call()?;
        ensure!(
            response.status().is_success(),
            "Unexpected HTTP status {}",
            response.status()
        );
        read_limited(response.body_mut().as_reader(), max)
    }
    fn cache(&self) -> PathBuf {
        self.root
            .join(format!("catalog-{}.json", digest(self.key.as_bytes())))
    }
    fn cached(&self) -> Result<Index> {
        let path = self.cache();
        if !path.try_exists()? {
            return Ok(Index::default());
        }
        Index::verify(&read_file(&path, INDEX_LIMIT)?, &self.key)
    }
    fn refresh(&mut self) -> Result<()> {
        let bytes = self.fetch("catalog.json", INDEX_LIMIT)?;
        let next = Index::verify(&bytes, &self.key)?;
        next.check_after(&self.index)?;
        if next.revision != self.index.revision {
            atomic(&self.cache(), &bytes)?;
            self.index = next;
        }
        Ok(())
    }
    pub fn active(&self, id: &str) -> Option<&Release> {
        self.installed.active.get(id)
    }
    pub fn updates(&self, i: usize) -> bool {
        let r = &self.index.resources[i];
        self.active(&r.meta.id).is_some_and(|old| r.newer_than(old))
    }
    pub fn plan(&self, index: usize) -> Result<Vec<&Release>> {
        let mut todo = vec![
            self.index
                .resources
                .get(index)
                .context("Unknown resource")?,
        ];
        let mut next = self.installed.active.clone();
        let mut changes = vec![];
        let mut seen = HashSet::new();
        while let Some(item) = todo.pop() {
            let id = &item.meta.id;
            if !seen.insert(id) {
                continue;
            }
            ensure!(
                self.active(id)
                    .is_none_or(|old| item.newer_than(old) || old.sha256 == item.sha256),
                "Incompatible release of {}",
                item.meta.title
            );
            next.insert(id.clone(), item.clone());
            changes.push(item);
            for dep in &item.meta.dependencies {
                let req = VersionReq::parse(&dep.requirement)?;
                if next.get(&dep.id).is_some_and(|r| accepts(r, &req)) {
                    continue;
                }
                let found = self
                    .index
                    .resources
                    .iter()
                    .find(|r| r.meta.id == dep.id && accepts(r, &req))
                    .with_context(|| format!("Missing {} {}", dep.id, req))?;
                todo.push(found);
            }
        }
        check_graph(&next)?;
        Ok(changes)
    }
    fn local(&self, release: &Release) -> Result<Package> {
        release.validate()?;
        release.open(&read_file(&self.root.join(release.path()), release.bytes)?)
    }
    fn activate(&mut self, index: usize, unmanaged: &HashSet<String>) -> Result<()> {
        fs::create_dir_all(&self.root)?;
        let lock = fs::File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.root.join("library.lock"))?;
        lock.try_lock().context("Library already being updated")?;
        let state = self.root.join("installed.json");
        if state.try_exists()? {
            let current: Installed = serde_json::from_slice(&fs::read(&state)?)?;
            ensure!(
                serde_json::to_vec(&current)? == serde_json::to_vec(&self.installed)?,
                "Library changed. Refresh before installing."
            );
        } else {
            ensure!(
                self.installed.active.is_empty(),
                "Library moved. Refresh first."
            )
        }
        let mut next = self.installed.clone();
        let changes = self.plan(index)?;
        for item in &changes {
            let id = &item.meta.id;
            ensure!(
                !unmanaged.contains(id),
                "A local resource already uses ID {id}"
            );
            next.active.insert(id.clone(), (*item).clone());
        }
        for item in changes {
            item.validate()?;
            if self.local(item).is_err() {
                let data = self.fetch(&item.path(), item.bytes)?;
                item.open(&data)?;
                atomic(&self.root.join(item.path()), &data)?;
            }
        }
        // An already installed dependency may have disappeared from disk.
        // Never activate its dependents based on the receipt alone.
        let mut checked = HashSet::new();
        for dep in next.active.values().flat_map(|r| &r.meta.dependencies) {
            if checked.insert(&dep.id) {
                self.local(&next.active[&dep.id])
                    .with_context(|| format!("Repair {} before updating", dep.id))?;
            }
        }
        // Immutable blobs may have been staged. Only this single rename makes them active.
        atomic(&state, &serde_json::to_vec_pretty(&next)?)?;
        // Only discard superseded local downloads after the new receipt is durable.
        for (id, old) in &self.installed.active {
            if next.active[id].sha256 != old.sha256 {
                let _ = fs::remove_file(self.root.join(old.path()));
            }
        }
        self.installed = next;
        Ok(())
    }
    pub fn attach(mut self, mut catalog: Catalog, refresh: bool) -> Catalog {
        match self.cached() {
            Ok(idx) => self.index = idx,
            Err(e) => catalog.errors.push(format!("Cached catalog: {e:#}")),
        }
        if refresh && let Err(e) = self.refresh() {
            catalog.errors.push(format!("Catalog refresh: {e:#}"))
        }
        for item in self.installed.active.values() {
            match self.local(item) {
                Ok(book) => {
                    if let Some(i) = catalog.books.iter().position(|p| p.meta.id == book.meta.id) {
                        catalog.books.remove(i);
                        catalog
                            .errors
                            .push(format!("Duplicate local ID {}", book.meta.id));
                    }
                    catalog.books.push(book)
                }
                Err(e) => catalog.errors.push(format!("{}: {e:#}", item.meta.title)),
            }
        }
        catalog.store = Some(self);
        catalog
    }
    pub fn run(mut self, change: Change, extra: &[PathBuf]) -> Result<Catalog> {
        let local = Catalog::local(extra);
        let Change::Install(index) = change else {
            let store = Self::open(self.root, self.origin, self.key)?;
            return Ok(store.attach(local, true));
        };
        self.activate(
            index,
            &local.books.iter().map(|b| b.meta.id.clone()).collect(),
        )?;
        Ok(self.attach(local, false))
    }
}
