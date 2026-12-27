// SPDX-License-Identifier: MPL-2.0
use super::*;

impl Session {
    pub(crate) fn installed_doc(&self, id: &str) -> Option<usize> {
        self.docs.iter().position(|d| {
            matches!(d.source, Source::Package { data: Some(_), .. }) && d.edition_id() == id
        })
    }
}

impl Desk {
    pub(super) fn listing(&mut self, i: usize) {
        if let Some(store) = &self.session.store
            && let Some(r) = store.index.resources.get(i)
        {
            let id = r.meta.id.clone();
            let category = Some(r.meta.kind.section());
            if let Some(b) = self.browser() {
                b.visit(Page {
                    listing: Some(id),
                    category,
                    destination: if b.current.destination == Destination::Mine {
                        Destination::Discover
                    } else {
                        b.current.destination
                    },
                    ..b.current.list()
                });
            }
        }
    }
    pub fn downloading(&self) -> bool {
        self.download.is_some()
    }
    pub(super) fn start_download(&mut self, change: Change) {
        if self.downloading() {
            return;
        }
        let Some(store) = self.session.store.clone() else {
            return;
        };
        let folders = self.session.folders.clone();
        self.session.busy = true;
        self.download = Some(std::thread::spawn(move || store.run(change, &folders)));
    }
    pub fn download_ready(&self) -> bool {
        self.download.as_ref().is_some_and(|job| job.is_finished())
            && self.editor.is_none()
            && self.picker.is_none()
            && self.drag.is_none()
            && self.marker.is_none()
    }
    pub(super) fn poll_download(&mut self) {
        if !self.download_ready() {
            return;
        }
        self.session.busy = false;
        match self.download.take().unwrap().join() {
            Ok(Ok(catalog)) => self.apply_catalog(catalog),
            Ok(Err(error)) => self.message(format!("Library: {error:#}")),
            Err(_) => self.message("Library task failed.".into()),
        }
    }
}
