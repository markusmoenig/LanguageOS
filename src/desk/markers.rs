// SPDX-License-Identifier: MPL-2.0
use super::*;

#[derive(Clone, Copy)]
pub(crate) struct MarkerDrag {
    pub doc: usize,
    pub from: usize,
    pub origin: [f32; 2],
    pub moved: bool,
}

impl MarkerDrag {
    pub fn target(self, session: &Session, hit: Hit) -> Option<Span> {
        let Action::Word(word) = hit.action else {
            return None;
        };
        let i = hit.window?;
        let w = session.windows.get(i)?;
        if i + 1 != session.windows.len() || w.doc != self.doc || !w.layout.aligned {
            return None;
        }
        let doc = &session.docs[self.doc];
        // Include an opening quote or bracket with its word. The package
        // format only permits breaks between whitespace-separated tokens.
        let prefix = doc.source.text().get(..word.start)?;
        let to = word.start - prefix.rsplit(char::is_whitespace).next()?.len();
        doc.alignment()?.can_move(self.from, to).then_some(Span {
            start: to,
            end: word.start,
        })
    }
}

impl Desk {
    pub fn moving_marker(&self) -> bool {
        self.marker.is_some_and(|m| m.moved)
    }

    pub(super) fn finish_marker(&mut self, marker: MarkerDrag) {
        let Some(w) = self.session.windows.last_mut() else {
            return;
        };
        if w.doc != marker.doc || !w.layout.aligned {
            return;
        }
        if !marker.moved {
            w.jump = Some(marker.from);
            self.sync_readers(self.session.windows.len() - 1, marker.from);
        } else if let Some(to) = self.hit().and_then(|hit| marker.target(&self.session, hit))
            && self.session.docs[marker.doc].move_section(marker.from, to.start)
        {
            self.reflow_markers(marker.doc);
        }
    }

    pub fn undo_section(&mut self) {
        if let Some(i) = self.reader() {
            let w = &self.session.windows[i];
            if w.layout.aligned && self.session.docs[w.doc].undo_section() {
                self.reflow_markers(w.doc);
            }
        }
    }

    fn reflow_markers(&mut self, doc: usize) {
        for w in self.session.windows.iter_mut().chain(
            self.session
                .parked
                .iter_mut()
                .flat_map(|p| p.windows.iter_mut()),
        ) {
            if w.doc == doc && w.layout.aligned {
                w.layout.width = 0.;
            }
        }
        self.hits.clear();
    }
}
