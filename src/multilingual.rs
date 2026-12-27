// SPDX-License-Identifier: MPL-2.0
use crate::{document::Span, paint::Rect};
use swash::text::{Codepoint, Script};
use unicode_bidi::BidiInfo;
use unicode_segmentation::UnicodeSegmentation;

pub fn dictionary_breaks(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(
            c.script(),
            Script::Thai
                | Script::Han
                | Script::Hiragana
                | Script::Katakana
                | Script::Lao
                | Script::Khmer
                | Script::Myanmar
        )
    })
}
pub fn words(s: &str) -> Box<dyn Iterator<Item = (usize, &str)> + '_> {
    if !dictionary_breaks(s) {
        return Box::new(s.split_word_bound_indices());
    }
    let segmenter = icu_segmenter::WordSegmenter::new_auto(Default::default());
    let mut start = 0;
    Box::new(segmenter.segment_str(s).skip(1).map(move |end| {
        let index = start;
        start = end;
        (index, &s[index..end])
    }))
}
pub fn bidi(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(
            unicode_bidi::bidi_class(c),
            unicode_bidi::BidiClass::R
                | unicode_bidi::BidiClass::AL
                | unicode_bidi::BidiClass::RLE
                | unicode_bidi::BidiClass::RLI
        )
    })
}

// Move hit rectangles, never the source indices used for citations, links and copying.
pub fn position(text: &str, items: &mut [(Span, Rect, bool)], width: f32) {
    if !bidi(text) {
        return;
    }
    let info = BidiInfo::new(text, None);
    for line in items.chunk_by_mut(|a, b| a.1.1 == b.1.1) {
        let start = line[0].0.start;
        let para = &info.paragraphs[info.paragraphs.partition_point(|p| p.range.end <= start)];
        let levels = line
            .iter()
            .map(|(s, _, _)| info.levels[s.start])
            .collect::<Vec<_>>();
        if !para.level.is_rtl() && levels.iter().all(|l| l.is_ltr()) {
            continue;
        }
        let mut units = vec![];
        for (i, (_, r, _)) in line.iter().enumerate() {
            if i > 0 {
                let prev = line[i - 1].1;
                let gap = r.0 - prev.0 - prev.2;
                if gap > 0.01 {
                    units.push((None, gap, info.levels[line[i - 1].0.end]));
                }
            }
            units.push((Some(i), r.2, levels[i]));
        }
        let mut x = if para.level.is_rtl() {
            (width - units.iter().map(|u| u.1).sum::<f32>()).max(0.)
        } else {
            line[0].1.0
        };
        for index in BidiInfo::reorder_visual(&units.iter().map(|u| u.2).collect::<Vec<_>>()) {
            let (slot, w, _) = units[index];
            if let Some(i) = slot {
                line[i].1.0 = x;
            }
            x += w;
        }
    }
}
#[test]
fn international_word_positions() {
    for s in ["ภาษาไทยเป็นภาษา", "日本語の本", "学习中文"] {
        let parts = words(s).collect::<Vec<_>>();
        assert!(parts.len() > 1, "{s}");
        assert_eq!(parts.iter().map(|p| p.1).collect::<String>(), s);
    }
    for s in ["שלום עולם", "كتاب جميل"] {
        let mut items = words(s)
            .filter(|(_, w)| !w.trim().is_empty())
            .enumerate()
            .map(|(i, (start, w))| {
                (
                    Span {
                        start,
                        end: start + w.len(),
                    },
                    Rect(i as f32 * 25., 0., 20., 21.),
                    true,
                )
            })
            .collect::<Vec<_>>();
        position(s, &mut items, 100.);
        assert_eq!(items[0].1.0, 80.);
        assert_eq!(items[1].1.0, 55.);
        assert!(items[0].0.start < items[1].0.start);
    }
}
