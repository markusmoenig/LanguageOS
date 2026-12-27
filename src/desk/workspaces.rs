// SPDX-License-Identifier: MPL-2.0
//! Desks share documents and notebooks. A change of Desk moves only views,
//! loose paper, the appearance and the last reading positions.
use super::*;
use std::collections::{BTreeMap, HashSet};

#[derive(Serialize, Deserialize)]
pub(crate) struct Workspace {
    pub name: String,
    pub course: Option<String>,
    pub windows: Vec<Window>,
    pub slips: Vec<Slip>,
    pub last_notebook: Option<NotebookView>,
    pub positions: BTreeMap<usize, usize>,
    skin: Skin,
    scholar_bg: u32,
}

impl Session {
    pub(super) fn swap_desk(&mut self, i: usize) {
        use std::mem::swap;
        let other = &mut self.parked[i];
        self.parked_main = match self.parked_main {
            None => Some(i),
            Some(main) if main == i => None,
            main => main,
        };
        swap(&mut self.course, &mut other.course);
        swap(&mut self.name, &mut other.name);
        swap(&mut self.windows, &mut other.windows);
        swap(&mut self.slips, &mut other.slips);
        swap(&mut self.last_notebook, &mut other.last_notebook);
        swap(&mut self.positions, &mut other.positions);
        swap(&mut self.skin, &mut other.skin);
        swap(&mut self.scholar_bg, &mut other.scholar_bg);
    }

    pub(super) fn validate_desks(&mut self) -> Option<()> {
        if self.parked_main.is_some_and(|i| i >= self.parked.len()) {
            return None;
        }
        let mut names = HashSet::new();
        for i in 0..=self.parked.len() {
            if i > 0 {
                self.swap_desk(i - 1);
            }
            if self.name.trim().is_empty() || !names.insert(self.name.to_lowercase()) {
                return None;
            }
            for (&id, &pos) in &self.positions {
                let doc = self.docs.get(id)?;
                if doc.source.available() && !doc.source.text().is_char_boundary(pos) {
                    return None;
                }
            }
            self.validate_views()?;
            if i > 0 {
                self.swap_desk(i - 1);
            }
        }
        Some(())
    }
}

impl Desk {
    pub(super) fn switch_desk(&mut self, i: usize) {
        self.cancel_drag();
        self.active_slip = None;
        self.confirm_slip = None;
        self.picker = None;
        self.menu = None;
        self.focus = false;
        self.show_help = false;
        self.hits.clear();
        self.session.swap_desk(i);
        self.resize(self.size);
    }

    pub(super) fn name_desk(&mut self, new: bool, text: &str) {
        let s = &mut self.session;
        if text.is_empty()
            || (new && s.name.to_lowercase() == text.to_lowercase())
            || s.parked
                .iter()
                .any(|p| p.name.to_lowercase() == text.to_lowercase())
        {
            let mut e = Editor::new(Edit::DeskName(new), text.into());
            e.selected_all = true;
            e.invalid = true;
            self.editor = Some(e);
            return;
        }
        if new {
            self.create_desk(text);
            self.browse();
        } else {
            s.name = text.into();
        }
    }
    pub(super) fn create_desk(&mut self, text: &str) {
        let s = &mut self.session;
        let i = s.parked.len();
        s.parked.push(Workspace {
            name: text.into(),
            course: None,
            windows: vec![],
            slips: vec![],
            positions: Default::default(),
            last_notebook: None,
            skin: s.skin,
            scholar_bg: s.scholar_bg,
        });
        self.switch_desk(i);
    }
}
