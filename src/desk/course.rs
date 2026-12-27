// SPDX-License-Identifier: MPL-2.0
//! Study is a starting arrangement of ordinary, independently usable windows.
use super::*;
use crate::publication::Widget;

impl Desk {
    pub(super) fn study_course(&mut self, id: usize) {
        let s = &self.session;
        let book = s.docs[id].source.package().unwrap();
        let key = book.key.clone();
        let publication = book.publication.as_ref().unwrap();
        let first = publication.start;
        let template = &publication.desk;
        let title = template.name.clone();
        let notebook = template.notebook.clone();
        let panes = template.arrange(self.size);
        if let Some(i) = s
            .parked
            .iter()
            .position(|d| d.course.as_ref() == Some(&key))
        {
            self.switch_desk(i);
        }
        if self.session.course.as_ref() == Some(&key) {
            if let Some(i) = self
                .session
                .windows
                .iter()
                .rposition(|w| w.kind == Reader && w.doc == id)
            {
                self.raise(i);
            } else {
                let pos = self.session.positions.get(&id).copied().unwrap_or(first);
                self.open(Reader, id, None);
                self.session.windows.last_mut().unwrap().jump = Some(pos);
            }
            return;
        }
        let mut name = title.clone();
        let mut suffix = 2;
        while self.session.name.to_lowercase() == name.to_lowercase()
            || self
                .session
                .parked
                .iter()
                .any(|w| w.name.to_lowercase() == name.to_lowercase())
        {
            name = format!("{title} {suffix}");
            suffix += 1;
        }
        let Some(panes) = panes else { return };
        self.create_desk(&name);
        let s = &mut self.session;
        s.course = Some(key.clone());
        for (widget, rect) in panes {
            let mut w = Window::new(widget.kind(), rect, id, None);
            match widget {
                Widget::Reader => w.jump = Some(first),
                Widget::Notebook => {
                    let title = notebook.as_ref().unwrap();
                    let index = s
                        .notebooks
                        .iter()
                        .position(|n| &n.title == title)
                        .unwrap_or_else(|| {
                            s.notebooks.push(Journal::new(title, s.lang));
                            s.notebooks.len() - 1
                        });
                    w.notebook.as_mut().unwrap().book = index;
                }
                Widget::Tool(role) => {
                    let resource = s
                        .docs
                        .iter()
                        .position(|doc| {
                            doc.source
                                .package()
                                .and_then(|p| p.component.as_ref())
                                .is_some_and(|c| c.parent == key && c.role == role)
                        })
                        .expect("validated publication tool");
                    w.doc = resource;
                    w.choose(Some(resource));
                }
            }
            s.windows.push(w);
        }
        let reader = s.windows.iter().position(|w| w.kind == Reader).unwrap();
        self.raise(reader);
        self.sync_course();
    }

    // Only a change of lesson resets a pane. Browsing and searching a guide
    // within the lesson must not be undone by the next frame.
    pub(super) fn sync_course(&mut self) {
        let s = &mut self.session;
        let Some(key) = s.course.as_ref() else { return };
        let Some((w, book)) = s.windows.iter().rev().find_map(|w| {
            if w.kind != Reader {
                return None;
            }
            let p = s.docs.get(w.doc)?.source.package()?;
            (&p.key == key).then_some((w, p))
        }) else {
            return;
        };
        let Some(publication) = &book.publication else {
            return;
        };
        let v = book.volume.as_ref().unwrap();
        let pos = w
            .jump
            .or_else(|| {
                let items = &w.layout.items;
                let i = items.partition_point(|(_, r, _)| r.1 + r.3 < w.scroll);
                items.get(i).map(|x| x.0.start)
            })
            .or(w.top)
            .unwrap_or(0);
        let ch = &v.chapters[v.chapter_at(pos)];
        if ch.book != publication.lessons {
            return;
        }
        for pane in &mut s.windows {
            if pane.topic.is_none() || pane.lesson == Some(ch.number) {
                continue;
            }
            let Some(source) = pane
                .resource
                .and_then(|i| s.docs.get(i)?.source.package()?.component.as_ref())
                .filter(|src| src.follow_lesson && &src.parent == key)
            else {
                continue;
            };
            let topic = source
                .sections
                .iter()
                .position(|&(lesson, _)| lesson == ch.number);
            pane.lesson = Some(ch.number);
            if pane.selection.reveal {
                continue;
            }
            pane.no_topic = topic.is_none();
            pane.topic = Some(topic.unwrap_or(0));
            pane.last_topic = pane.topic.unwrap();
            pane.selection.range = None;
            pane.topic_filter.clear();
            pane.topic_hits = None;
            pane.scroll = 0.;
        }
    }

    pub(super) fn course_source(&mut self, pos: usize) -> Option<()> {
        let s = &self.session;
        let link = s
            .docs
            .get(s.windows.last()?.resource?)?
            .source
            .package()?
            .component
            .as_ref()?;
        let id = s
            .docs
            .iter()
            .position(|d| d.source.package().is_some_and(|p| p.key == link.parent))?;
        let doc = &s.docs[id];
        let word = doc
            .words
            .get(doc.words.partition_point(|word| word.start < pos))
            .copied()?;
        if let Some(i) = s
            .windows
            .iter()
            .rposition(|w| w.kind == Reader && w.doc == id)
        {
            self.raise(i);
        } else {
            self.open(Reader, id, None);
        }
        let reader = self.session.windows.last_mut()?;
        reader.jump = Some(pos);
        reader.span = Some(word);
        reader.reveal = false;
        Some(())
    }
}
