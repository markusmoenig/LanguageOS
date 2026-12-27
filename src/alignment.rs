// SPDX-License-Identifier: MPL-2.0
//! Optional display boundaries within an edition's own passages.
//! Neither byte offsets in the source nor the edition's citations change.
use crate::packages::Passage;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize)]
pub struct Correction {
    pub anchors: Vec<String>,
    pub from: usize,
    pub to: usize,
}

pub struct Segment {
    pub start: usize,
    pub original: usize,
    pub fixed: bool,
    pub anchors: Vec<String>,
    pub label: String,
}

#[derive(Default)]
pub struct Alignment {
    pub segments: Vec<Segment>,
    starts: HashMap<String, usize>,
}

impl Alignment {
    pub fn parse(data: &str, rows: &[Passage]) -> Result<Self> {
        let mut map = Self::default();
        let mut lines = data.lines();
        let mut base = 0;
        for row in rows {
            let address = row.address.as_deref().context("missing passage address")?;
            let mut fields = lines.next().context("missing alignment row")?.split('\t');
            let mut checksum = crc32fast::Hasher::new();
            for key in &row.anchors {
                checksum.update(key.as_bytes());
                checksum.update(&[0]);
            }
            checksum.update(row.text.as_bytes());
            ensure!(
                fields.next() == Some(address)
                    && fields.next() == Some(&format!("{:08x}", checksum.finalize())),
                "outdated alignment at {address}"
            );
            let mut previous = None;
            for anchor in &row.anchors {
                let offset = fields
                    .next()
                    .context("missing alignment offset")?
                    .parse::<usize>()?;
                ensure!(
                    previous.map_or(offset == 0, |p| offset >= p)
                        && row
                            .text
                            .get(offset..)
                            .and_then(|s| s.chars().next())
                            .is_some_and(|c| !c.is_whitespace())
                        && (offset == 0 || row.text[..offset].ends_with(char::is_whitespace)),
                    "invalid word boundary at {anchor}"
                );
                let start = base + offset;
                ensure!(
                    map.starts.insert(anchor.clone(), start).is_none(),
                    "duplicate alignment anchor {anchor}"
                );
                if previous == Some(offset) {
                    let segment = map.segments.last_mut().unwrap();
                    let last = anchor.rsplit('.').next().unwrap();
                    segment.label = format!("{}–{}", segment.anchors[0], last);
                    segment.anchors.push(anchor.clone());
                } else {
                    map.segments.push(Segment {
                        start,
                        original: start,
                        fixed: offset == 0,
                        anchors: vec![anchor.clone()],
                        label: anchor.clone(),
                    });
                }
                previous = Some(offset);
            }
            ensure!(fields.next().is_none(), "extra offset at {address}");
            // Same separator as the numbered passage reader.
            base += row.text.len() + 2;
        }
        ensure!(lines.next().is_none(), "extra alignment rows");
        Ok(map)
    }

    pub fn at(&self, pos: usize) -> Option<&Segment> {
        let index = self.segments.partition_point(|part| part.start <= pos);
        self.segments.get(index.checked_sub(1)?)
    }

    // A translation can move a break only within its two adjacent spans.
    // Keep a shared range together, including when looking it up in reverse.
    pub fn can_move(&self, from: usize, to: usize) -> bool {
        let Ok(i) = self.segments.binary_search_by_key(&from, |s| s.start) else {
            return false;
        };
        i > 0
            && !self.segments[i].fixed
            && self.segments[i - 1].start < to
            && self.segments.get(i + 1).is_none_or(|s| to < s.start)
            && from != to
    }

    pub fn apply(&mut self, text: &str, edit: &Correction, undo: bool) -> bool {
        let (from, to) = if undo {
            (edit.to, edit.from)
        } else {
            (edit.from, edit.to)
        };
        if !self.can_move(from, to)
            || !text
                .get(..to)
                .is_some_and(|s| s.ends_with(char::is_whitespace))
            || text[to..].chars().next().is_none_or(char::is_whitespace)
        {
            return false;
        }
        let i = self.segments.partition_point(|s| s.start < from);
        let segment = &mut self.segments[i];
        if segment.anchors != edit.anchors {
            return false;
        }
        segment.start = to;
        for key in &segment.anchors {
            self.starts.insert(key.clone(), to);
        }
        true
    }

    pub fn target(&self, anchors: &[String]) -> Option<usize> {
        anchors
            .iter()
            .filter_map(|k| self.starts.get(k))
            .copied()
            .min()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_requires_matching_text_anchor_order_and_word_boundaries() {
        let mut rows: Vec<Passage> = serde_json::from_str(
            &std::fs::read_to_string("data/library/gallic-war.mcdevitte.losbook/passages.json")
                .unwrap(),
        )
        .unwrap();
        rows.truncate(1);
        let file =
            std::fs::read_to_string("data/library/gallic-war.mcdevitte.losbook/alignment.tsv")
                .unwrap();
        let line = file.lines().next().unwrap();
        assert!(Alignment::parse(line, &rows).is_ok());
        for bad in [
            line.replace("\t169\t", "\t170\t"),
            line.replace("\t169\t", "\t999999\t"),
            format!("{line}\t1"),
            line.replace("\t169\t", "\t"),
        ] {
            assert!(Alignment::parse(&bad, &rows).is_err());
        }
        rows[0].anchors.swap(0, 1);
        assert!(Alignment::parse(line, &rows).is_err());
        rows[0].anchors.swap(0, 1);
        rows[0].text.push('!');
        assert!(Alignment::parse(line, &rows).is_err());
    }
}
