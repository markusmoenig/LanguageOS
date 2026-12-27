// SPDX-License-Identifier: MPL-2.0
//! Declarative opening layouts. The host owns window minimum sizes and chrome.
use super::*;
use crate::{desk::Kind, paint::Rect};
use std::num::NonZeroU16;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Template {
    pub name: String,
    pub start: String,
    pub notebook: Option<String>,
    layouts: Vec<Layout>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Layout {
    min_width: u16,
    min_height: u16,
    gap: u8,
    columns: Vec<Column>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Column {
    weight: NonZeroU16,
    rows: Vec<Row>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    widget: Widget,
    weight: NonZeroU16,
}

#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Widget {
    Reader,
    Notebook,
    Tool(Role),
}

impl Widget {
    pub fn kind(self) -> Kind {
        match self {
            Self::Reader => Kind::Reader,
            Self::Notebook => Kind::Notebook,
            Self::Tool(Role::Dictionary | Role::Reverse) => Kind::Dictionary,
            Self::Tool(_) => Kind::Grammar,
        }
    }
}

impl Template {
    pub(super) fn validate(&self, roles: &HashSet<Role>) -> Result<()> {
        ensure!(
            !self.name.trim().is_empty()
                && self.name.trim() == self.name
                && !self.name.contains(char::is_control),
            "Invalid Desk name"
        );
        for layout in &self.layouts {
            ensure!((8..=64).contains(&layout.gap), "Invalid Desk gap");
            let mut seen = HashSet::new();
            for col in &layout.columns {
                ensure!(!col.rows.is_empty(), "Empty Desk column");
                for row in &col.rows {
                    ensure!(seen.insert(row.widget), "Duplicate Desk widget");
                    match row.widget {
                        Widget::Tool(role) => {
                            ensure!(roles.contains(&role), "Missing Desk resource")
                        }
                        Widget::Notebook => ensure!(
                            self.notebook.as_ref().is_some_and(|n| !n.trim().is_empty()),
                            "Missing notebook title"
                        ),
                        Widget::Reader => {}
                    }
                }
            }
            ensure!(seen.contains(&Widget::Reader), "Missing Desk reader");
        }
        ensure!(
            self.arrange([860., 610.]).is_some(),
            "No layout for minimum Desk size"
        );
        Ok(())
    }

    pub fn arrange(&self, size: [f32; 2]) -> Option<Vec<(Widget, Rect)>> {
        self.layouts.iter().find_map(|l| l.arrange(size))
    }
}

impl Layout {
    fn arrange(&self, [width, height]: [f32; 2]) -> Option<Vec<(Widget, Rect)>> {
        if width < self.min_width.into() || height < self.min_height.into() {
            return None;
        }
        let gap = f32::from(self.gap);
        let widths = split(
            width,
            gap,
            self.columns.iter().map(|col| {
                let min = col
                    .rows
                    .iter()
                    .map(|r| r.widget.kind().minimum()[0])
                    .fold(0., f32::max);
                (col.weight, min)
            }),
        )?;
        let mut panes = vec![];
        let mut x = gap;
        for (col, w) in self.columns.iter().zip(widths) {
            let mut y = 42. + gap;
            let heights = split(
                height - 42. - 35.,
                gap,
                col.rows
                    .iter()
                    .map(|r| (r.weight, r.widget.kind().minimum()[1])),
            )?;
            for (row, h) in col.rows.iter().zip(heights) {
                panes.push((row.widget, Rect(x, y, w, h)));
                y += h + gap;
            }
            x += w + gap;
        }
        Some(panes)
    }
}

// Give undersized panes their minimum first, then divide the remaining
// space in the proportions chosen by the publisher.
fn split(total: f32, gap: f32, items: impl Iterator<Item = (NonZeroU16, f32)>) -> Option<Vec<f32>> {
    let items: Vec<_> = items.collect();
    let mut space = total - gap * (1 + items.len()) as f32;
    if space < items.iter().map(|(_, min)| min).sum::<f32>() {
        return None;
    }
    let mut weight = items.iter().map(|(w, _)| f32::from(w.get())).sum::<f32>();
    let mut sizes = vec![0.; items.len()];
    loop {
        let mut fixed = false;
        for (size, &(w, min)) in sizes.iter_mut().zip(&items) {
            let w = f32::from(w.get());
            if *size == 0. && space * w < min * weight {
                *size = min;
                space -= min;
                weight -= w;
                fixed = true;
            }
        }
        if !fixed {
            break;
        }
    }
    for (size, (w, _)) in sizes.iter_mut().zip(items) {
        if *size == 0. {
            *size = space * f32::from(w.get()) / weight;
        }
    }
    Some(sizes)
}
