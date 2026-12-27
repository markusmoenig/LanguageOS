// SPDX-License-Identifier: MPL-2.0
//! Two linked readers can share vertical coordinates at ordered section or passage anchors.
//! All other combinations use independent layouts and passage-based jumps.
use super::*;

impl Ui<'_> {
    pub(super) fn marker_preview(
        &mut self,
        drag: MarkerDrag,
        s: &Session,
        [width, height]: [f32; 2],
    ) {
        let Some(seg) = s.docs[drag.doc]
            .alignment()
            .and_then(|map| map.at(drag.from))
        else {
            return;
        };
        let hit = self
            .hits
            .iter()
            .rev()
            .find(|h| h.rect.contains(self.mouse))
            .copied();
        let target = hit.and_then(|h| drag.target(s, h).map(|to| (h.rect, to)));
        let (x, y, label, color) = if let Some((r, to)) = target {
            let doc = &s.docs[drag.doc];
            let size = s.windows.last().unwrap().layout.size;
            let prefix = doc.slice(to);
            let x = r.0 - self.c.width(Roman, size, prefix) - 2.;
            self.c.fill(Rect(x, r.1, 2., r.3), 0., BLUE);
            self.c
                .fill(Rect(x, r.1 + r.3 - 1., r.0 + r.2 - x, 1.5), 0., BLUE);
            (x, r.1 - 26., seg.label.as_str(), BLUE)
        } else {
            (
                self.mouse[0] + 12.,
                self.mouse[1] - 34.,
                self.t(
                    "Drop on a word between adjacent markers",
                    "Auf ein Wort zwischen Nachbarmarken ziehen",
                    "Verbum inter signa vīcīna ēlige",
                ),
                INK,
            )
        };
        let w = self.c.width(UiFont, 13., label) + 16.;
        let x = x.min(width - w - 4.).max(4.);
        let y = y.min(height - 28.).max(4.);
        self.c.fill(Rect(x, y, w, 24.), 3., color);
        self.c.text(UiFont, 13., x + 8., y + 17., label, PAPER);
    }
}

fn dimensions(w: &Window) -> (f32, f32) {
    (
        (w.rect.2 - 18. - 51. - 24.).min(940.),
        18. + w.zoom as f32 * 1.5,
    )
}

fn same_layout(a: &Window, b: &Window) -> bool {
    let (width, size) = dimensions(a);
    a.layout.peer == Some(b.doc) && a.layout.size == size && a.layout.width == width
}

// Pair the first lines of corresponding passages. A pair can span several
// paragraphs on either side. Missing passages leave space in the other reader.
fn paired_starts(translation: &Document, original: &Document) -> Option<Vec<(usize, usize)>> {
    let source = original.source.package()?;
    let vol = source.volume.as_ref()?;
    if !source.anchors.is_empty()
        || original.source.draft().is_some()
        || translation.source.draft().is_some()
    {
        return None;
    }
    let mut starts = Vec::new();
    if let Some(map) = translation.alignment() {
        if !map
            .segments
            .iter()
            .flat_map(|s| &s.anchors)
            .eq(&vol.sections)
        {
            return None;
        }
        let mut row = 0;
        for seg in &map.segments {
            starts.push((seg.start, original.paragraphs[row]));
            row += seg.anchors.len();
        }
    } else {
        let anchors = &translation.source.package()?.anchors;
        let locations: std::collections::HashMap<_, _> =
            vol.sections.iter().zip(&original.paragraphs).collect();
        let mut last = None;
        for (keys, &start) in anchors.iter().zip(&translation.paragraphs) {
            let mut positions = keys.iter().map(|key| locations.get(key).copied().copied());
            let first = positions.next()??;
            if last.is_none_or(|p| first > p) {
                starts.push((start, first));
            } else if last != Some(first) {
                return None;
            }
            last = Some(first);
            for next in positions {
                let next = next?;
                if next <= last? {
                    return None;
                }
                last = Some(next);
            }
        }
    }
    (!starts.is_empty()).then_some(starts)
}

pub(super) fn prepare(c: &mut Canvas, s: &mut Session, focus: bool) {
    let windows = &mut s.windows;
    let mut paired = vec![false; windows.len()];
    if !focus {
        for i in 0..windows.len() {
            let a = &windows[i];
            if !a.linked || a.kind != Reader {
                continue;
            }
            let translation = &s.docs[a.doc];
            if translation.alignment().is_none()
                && !translation
                    .source
                    .package()
                    .is_some_and(|p| !p.anchors.is_empty())
            {
                continue;
            }
            let mut peers = windows.iter().enumerate().filter(|(_, w)| {
                w.linked && w.kind == Reader && s.docs[w.doc].work() == translation.work()
            });
            let Some((first, _)) = peers.next() else {
                continue;
            };
            let Some((second, _)) = peers.next() else {
                continue;
            };
            if peers.next().is_some() {
                continue;
            }
            let j = if first == i { second } else { first };
            let b = &windows[j];
            let original = &s.docs[b.doc];
            if original.alignment().is_some() || original.scheme() != translation.scheme() {
                continue;
            }
            if same_layout(a, b) && same_layout(b, a) {
                // The active reader can request a keyboard selection or note reveal.
                let active = &windows[second];
                if active.reveal
                    && let Some(selection) = active.span
                {
                    let items = &active.layout.items;
                    let idx = items.partition_point(|(s, _, _)| s.end <= selection.start);
                    let body_height = active.rect.3 - 86.;
                    if let Some((_, rect, _)) = items.get(idx)
                        && (rect.1 < active.scroll || rect.1 + rect.3 > active.scroll + body_height)
                    {
                        let scroll = (rect.1 - body_height * 0.25).max(0.);
                        windows[first].scroll = scroll;
                        windows[second].scroll = scroll;
                    }
                    windows[second].reveal = false;
                }
                paired[i] = true;
                paired[j] = true;
                continue;
            }
            let Some(starts) = paired_starts(translation, original) else {
                continue;
            };
            let (before, after) = windows.split_at_mut(second);
            let (a, b) = if first == i {
                (&mut before[first], &mut after[0])
            } else {
                (&mut after[0], &mut before[first])
            };
            let (aid, bid) = (a.doc, b.doc);
            for (w, doc, peer) in [(&mut *a, translation, bid), (&mut *b, original, aid)] {
                let (width, size) = dimensions(w);
                w.layout.aligned = doc.alignment().is_some();
                w.layout.peer = Some(peer);
                typeset(c, doc, &mut w.layout, width, size);
            }
            // Each section gets the height of the longer rendering. Apply
            // accumulated padding once per word, only after a reflow.
            let mut offsets = [0., 0.];
            let mut from = [0, 0];
            for (a_start, b_start) in starts {
                let mut y = [0., 0.];
                for (k, (w, start)) in [(&mut *a, a_start), (&mut *b, b_start)]
                    .into_iter()
                    .enumerate()
                {
                    let items = &mut w.layout.items;
                    let end = items.partition_point(|(span, _, _)| span.start < start);
                    for (_, rect, _) in &mut items[from[k]..end] {
                        rect.1 += offsets[k];
                    }
                    from[k] = end;
                    y[k] = items[end].1.1 + offsets[k];
                }
                let top = y[0].max(y[1]);
                offsets[0] += top - y[0];
                offsets[1] += top - y[1];
            }
            let mut height = 0f32;
            for (k, w) in [&mut *a, &mut *b].into_iter().enumerate() {
                for (_, rect, _) in &mut w.layout.items[from[k]..] {
                    rect.1 += offsets[k];
                }
                height = height.max(w.layout.height + offsets[k]);
            }
            // Prefer the original's exact position if opening from mid-section.
            let start = b.jump.or(b.top).unwrap_or(0);
            let index = b
                .layout
                .items
                .partition_point(|(span, _, _)| span.end <= start);
            let scroll = b
                .layout
                .items
                .get(index)
                .map_or(0., |(_, r, _)| (r.1 - 10.).max(0.));
            for w in [a, b] {
                w.layout.height = height;
                w.scroll = scroll;
                w.jump = None;
            }
            paired[i] = true;
            paired[j] = true;
        }
    }
    for (w, active) in windows.iter_mut().zip(paired) {
        if !active && w.layout.peer.take().is_some() {
            w.layout.width = 0.;
        }
    }
}
