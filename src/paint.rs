// SPDX-License-Identifier: MPL-2.0
//! Logical layout coordinates become physical pixels only here.
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use swash::{
    CacheKey, FontRef,
    scale::{Render, ScaleContext, Source},
    shape::ShapeContext,
};
use zeno::{Mask, Stroke, Transform, Vector};

pub const SIDE: u32 = 4096;
#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize)]
pub struct Rect(pub f32, pub f32, pub f32, pub f32);
impl Rect {
    pub fn contains(self, [x, y]: [f32; 2]) -> bool {
        x >= self.0 && x < self.0 + self.2 && y >= self.1 && y < self.1 + self.3
    }
}
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub(crate) struct Quad {
    rect: [f32; 4],
    clip: [f32; 4],
    color: [f32; 4],
    params: [f32; 4],
    screen: [f32; 2],
}

// Background modes in desk.wgsl. Solid shapes and glyphs use 0 and 1.
pub(crate) enum Grain {
    Oak = 2,
    Plain = 3,
    Leather = 4,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Face {
    Ui,
    Bold,
    Roman,
    RomanBold,
    Italic,
    Title,
    Greek,
    GreekBold,
}
impl Face {
    fn for_text(self, s: &str) -> Self {
        if !crate::lexicon::greek(s) {
            self
        } else if matches!(self, Self::Bold | Self::RomanBold | Self::GreekBold) {
            Self::GreekBold
        } else {
            Self::Greek
        }
    }
}
struct Font {
    data: Vec<u8>,
    offset: u32,
    key: CacheKey,
}
impl Font {
    fn embedded(bytes: &[u8]) -> Result<Self> {
        let font = FontRef::from_index(bytes, 0).context("Invalid embedded font")?;
        Ok(Self {
            offset: font.offset,
            key: font.key,
            data: bytes.to_vec(),
        })
    }
    fn load(files: [&str; 4]) -> Result<Self> {
        #[cfg(target_os = "ios")]
        {
            // Resolve system faces through Core Text. iPadOS does not have the Mac font folders.
            let name = files[0]
                .split('.')
                .next()
                .unwrap_or_default()
                .replace(' ', "-");
            if let Some(path) = crate::ipad::font_path(&name)
                && let Ok(data) = std::fs::read(path)
                && let Some(font) = FontRef::from_index(&data, 0)
            {
                return Ok(Self {
                    offset: font.offset,
                    key: font.key,
                    data,
                });
            }
            Self::embedded(if name.ends_with("-Bold") {
                include_bytes!("../data/fonts/gentium/GentiumPlus-Bold.ttf")
            } else {
                include_bytes!("../data/fonts/gentium/GentiumPlus-Regular.ttf")
            })
        }
        #[cfg(not(target_os = "ios"))]
        {
            let roots = [
                "/System/Library/Fonts/Supplemental",
                "C:/Windows/Fonts",
                "/usr/share/fonts/truetype/liberation2",
                "/usr/share/fonts/truetype/dejavu",
            ];
            for (dir, file) in roots.iter().zip(files) {
                if let Ok(data) = std::fs::read(std::path::Path::new(dir).join(file))
                    && let Some(font) = FontRef::from_index(&data, 0)
                {
                    return Ok(Self {
                        offset: font.offset,
                        key: font.key,
                        data,
                    });
                }
            }
            anyhow::bail!("Missing system font. Tried {files:?}")
        }
    }
    fn get(&self) -> FontRef<'_> {
        FontRef {
            data: &self.data,
            offset: self.offset,
            key: self.key,
        }
    }
}

#[derive(Hash, Eq, PartialEq)]
enum Key {
    Glyph(usize, u16, u32, i32),
    Path(&'static str, u32, u32),
}
#[derive(Clone, Copy, Default)]
struct Stamp {
    rect: [u32; 4],
    left: i32,
    top: i32,
}

#[derive(Default)]
struct Atlas {
    map: HashMap<Key, Stamp>,
    x: u32,
    y: u32,
    row: u32,
}
impl Atlas {
    fn add(&mut self, key: Key, w: u32, h: u32, left: i32, top: i32) -> Option<Stamp> {
        if self.x + w > SIDE {
            self.x = 0;
            self.y += self.row;
            self.row = 0;
        }
        if self.y + h > SIDE || w > SIDE {
            return None;
        }
        let stamp = Stamp {
            rect: [self.x, self.y, w, h],
            left,
            top,
        };
        self.map.insert(key, stamp);
        self.x += w;
        self.row = self.row.max(h);
        Some(stamp)
    }
}

pub struct Canvas {
    pub(crate) size: [u32; 2],
    pub(crate) quads: Vec<Quad>,
    pub(crate) uploads: Vec<([u32; 4], Vec<u8>)>,
    pub(crate) scale: f32,
    fonts: Vec<Font>,
    missing: std::collections::HashSet<String>,
    shape: ShapeContext,
    raster: ScaleContext,
    atlas: Atlas,
    clip: [f32; 4],
}
impl Canvas {
    pub fn new() -> Result<Self> {
        Ok(Self {
            size: [0; 2],
            quads: vec![],
            uploads: vec![],
            scale: 1.,
            missing: Default::default(),
            fonts: vec![
                Font::load([
                    "Arial.ttf",
                    "arial.ttf",
                    "LiberationSans-Regular.ttf",
                    "DejaVuSans.ttf",
                ])?,
                Font::load([
                    "Arial Bold.ttf",
                    "arialbd.ttf",
                    "LiberationSans-Bold.ttf",
                    "DejaVuSans-Bold.ttf",
                ])?,
                Font::load([
                    "Georgia.ttf",
                    "georgia.ttf",
                    "LiberationSerif-Regular.ttf",
                    "DejaVuSerif.ttf",
                ])?,
                Font::load([
                    "Georgia Bold.ttf",
                    "georgiab.ttf",
                    "LiberationSerif-Bold.ttf",
                    "DejaVuSerif-Bold.ttf",
                ])?,
                Font::load([
                    "Georgia Italic.ttf",
                    "georgiai.ttf",
                    "LiberationSerif-Italic.ttf",
                    "DejaVuSerif-Italic.ttf",
                ])?,
                Font::load([
                    "Baskerville.ttc",
                    "georgia.ttf",
                    "LiberationSerif-Regular.ttf",
                    "DejaVuSerif.ttf",
                ])
                .context("Title font")?,
                Font::embedded(include_bytes!(
                    "../data/fonts/gentium/GentiumPlus-Regular.ttf"
                ))?,
                Font::embedded(include_bytes!("../data/fonts/gentium/GentiumPlus-Bold.ttf"))?,
            ],
            shape: ShapeContext::new(),
            raster: ScaleContext::new(),
            atlas: Atlas::default(),
            clip: [0.; 4],
        })
    }
    pub fn begin(&mut self, size: [u32; 2], scale: f32) {
        self.quads.clear();
        if self.scale != scale || self.atlas.y > SIDE * 3 / 4 {
            self.atlas = Atlas::default();
            self.uploads.clear();
        }
        self.size = size;
        self.scale = scale;
        self.unclip();
    }
    pub(crate) fn background(&mut self, color: u32, grain: Grain) {
        let [w, h] = self.size.map(|v| v as f32);
        self.quad(
            [0., 0., w, h],
            color,
            1.,
            [self.scale, 0., 0., grain as u32 as f32],
        );
    }
    pub fn unclip(&mut self) {
        self.clip = [0., 0., self.size[0] as f32, self.size[1] as f32]
    }
    pub fn clip(&mut self, Rect(x, y, w, h): Rect) {
        self.clip = [x, y, x + w, y + h].map(|n| (n * self.scale).round())
    }
    fn quad(&mut self, rect: [f32; 4], rgb: u32, a: f32, params: [f32; 4]) {
        let [_, r, g, b] = rgb.to_be_bytes().map(|v| v as f32 / 255.);
        self.quads.push(Quad {
            rect,
            color: [r, g, b, a],
            clip: self.clip,
            params,
            screen: self.size.map(|v| v as f32),
        })
    }
    pub fn fill(&mut self, Rect(x, y, w, h): Rect, r: f32, rgb: u32) {
        let [left, top, right, bottom] = [x, y, x + w, y + h].map(|n| (n * self.scale).round());
        self.quad(
            [left, top, right - left, bottom - top],
            rgb,
            1.,
            [r * self.scale, 0., 0., 0.],
        )
    }
    pub fn shadow(&mut self, Rect(x, y, w, h): Rect, r: f32, blur: f32, a: f32) {
        self.quad(
            [x, y, w, h].map(|n| n * self.scale),
            0x392316,
            a,
            [r * self.scale, blur * self.scale, 0., 0.],
        )
    }
    fn stamp(&mut self, stamp: Stamp, x: f32, y: f32, color: u32) {
        let [u, v, w, h] = stamp.rect.map(|n| n as f32);
        if w > 0. && h > 0. {
            self.quad(
                [x + stamp.left as f32, y - stamp.top as f32, w, h],
                color,
                1.,
                [u, v, 0., 1.],
            )
        }
    }
    /// Paths use a square 24-unit view box. A zero stroke means solid fill.
    pub fn icon(&mut self, path: &'static str, x: f32, y: f32, size: f32, stroke: f32, color: u32) {
        let px = (size * self.scale).round() as u32;
        let key = Key::Path(path, px, stroke.to_bits());
        let stamp = if let Some(&s) = self.atlas.map.get(&key) {
            s
        } else {
            let mut mask = Mask::new(path);
            let scale = px as f32 / 24.;
            mask.size(px, px)
                .transform(Some(Transform::scale(scale, scale)));
            if stroke > 0. {
                mask.style(
                    *Stroke::new(stroke)
                        .join(zeno::Join::Round)
                        .cap(zeno::Cap::Round),
                );
            }
            let (data, _) = mask.render();
            let Some(s) = self.atlas.add(key, px, px, 0, 0) else {
                return;
            };
            self.uploads.push((s.rect, data));
            s
        };
        self.stamp(
            stamp,
            (x * self.scale).round(),
            (y * self.scale).round(),
            color,
        );
    }
    fn font_for(&mut self, face: Face, cluster: &str) -> usize {
        let primary = face.for_text(cluster) as usize;
        let covers = |font: FontRef<'_>| {
            let map = font.charmap();
            cluster.chars().all(|c| {
                c.is_control()
                    || matches!(c, '\u{200C}' | '\u{200D}' | '\u{FE0F}')
                    || map.map(c) != 0
            })
        };
        if cluster.is_ascii() || covers(self.fonts[primary].get()) {
            return primary;
        }
        if let Some(i) = self.fonts.iter().position(|font| covers(font.get())) {
            return i;
        }
        if self.missing.contains(cluster) {
            return primary;
        }
        static SYSTEM: std::sync::LazyLock<fontdb::Database> = std::sync::LazyLock::new(|| {
            let mut db = fontdb::Database::new();
            db.load_system_fonts();
            db
        });
        let mut candidates = SYSTEM.faces().collect::<Vec<_>>();
        candidates.sort_by_key(|f| {
            let preferred = f.families.iter().any(|(n, _)| {
                n.starts_with("Noto") || n.starts_with("Hiragino") || n.starts_with("Yu Gothic")
            });
            (
                !preferred,
                f.style != fontdb::Style::Normal,
                f.weight.0.abs_diff(400),
            )
        });
        for face in candidates {
            if let Some(Some(font)) = SYSTEM.with_face_data(face.id, |data, i| {
                let f = FontRef::from_index(data, i as usize)?;
                covers(f).then(|| Font {
                    data: data.to_vec(),
                    offset: f.offset,
                    key: f.key,
                })
            }) {
                self.fonts.push(font);
                return self.fonts.len() - 1;
            }
        }
        self.missing.insert(cluster.to_owned());
        primary
    }

    fn shaped(
        &mut self,
        face: Face,
        size: f32,
        s: &str,
    ) -> Vec<(usize, swash::shape::cluster::Glyph)> {
        use swash::{
            shape::Direction,
            text::{Codepoint, Script},
        };
        use unicode_segmentation::UnicodeSegmentation;
        let mut glyphs = Vec::with_capacity(s.len());
        let mut shape = |this: &mut Self, font: usize, script: Script, rtl: bool, text: &str| {
            let mut shaper = this
                .shape
                .builder(this.fonts[font].get())
                .script(script)
                .direction(if rtl {
                    Direction::RightToLeft
                } else {
                    Direction::LeftToRight
                })
                .size(size)
                .build();
            shaper.add_str(text);
            let start = glyphs.len();
            shaper.shape_with(|c| {
                let base = glyphs.len();
                glyphs.extend(c.glyphs.iter().copied().map(|g| (font, g)));
                if rtl {
                    glyphs[base..].reverse();
                }
            });
            // Reverse clusters as units, preserving marks within each cluster.
            if rtl {
                glyphs[start..].reverse();
            }
        };
        if s.is_ascii() {
            shape(self, face as usize, Script::Latin, false, s);
            return glyphs;
        }
        let mut runs = vec![];
        if crate::multilingual::bidi(s) {
            let bidi = unicode_bidi::BidiInfo::new(s, None);
            for para in &bidi.paragraphs {
                let (levels, ranges) = bidi.visual_runs(para, para.range.clone());
                for range in ranges {
                    runs.push((levels[range.start].is_rtl(), &s[range]));
                }
            }
        } else {
            runs.push((false, s));
        }
        for (rtl, text) in runs {
            let mut parts: Vec<(usize, Script, usize, usize)> = vec![];
            let mut script = Script::Latin;
            for (i, cluster) in text.grapheme_indices(true) {
                let next = cluster.chars().next().unwrap().script();
                if !matches!(next, Script::Common | Script::Inherited) {
                    script = next;
                }
                let font = self.font_for(face, cluster);
                if let Some(last) = parts.last_mut()
                    && last.0 == font
                    && last.1 == script
                {
                    last.3 = i + cluster.len();
                } else {
                    parts.push((font, script, i, i + cluster.len()));
                }
            }
            if rtl {
                parts.reverse();
            }
            for (font, script, start, end) in parts {
                shape(self, font, script, rtl, &text[start..end]);
            }
        }
        glyphs
    }

    pub fn width(&mut self, f: Face, size: f32, s: &str) -> f32 {
        self.shaped(f, size, s).iter().map(|(_, g)| g.advance).sum()
    }
    pub fn center(&mut self, f: Face, size: f32, x: f32, y: f32, s: &str, color: u32) {
        let w = self.width(f, size, s);
        self.text(f, size, x - w / 2., y, s, color);
    }
    pub fn text(&mut self, f: Face, size: f32, x: f32, y: f32, s: &str, color: u32) {
        let glyphs = self.shaped(f, size, s);
        let mut pen = x;
        let px = size * self.scale;
        for (f, g) in glyphs {
            let gx = (pen + g.x) * self.scale;
            let gy = ((y - g.y) * self.scale).round();
            pen += g.advance;
            if gy + px < self.clip[1] || gy - 2. * px > self.clip[3] {
                continue;
            }
            let phase = ((gx - gx.floor()) * 4.).round() as i32;
            let key = Key::Glyph(f, g.id, px.to_bits(), phase);
            let stamp = if let Some(&s) = self.atlas.map.get(&key) {
                s
            } else {
                let mut scaler = self
                    .raster
                    .builder(self.fonts[f].get())
                    .size(px)
                    .hint(false)
                    .build();
                let Some(image) = Render::new(&[Source::Outline])
                    .offset(Vector::new(phase as f32 / 4., 0.))
                    .render(&mut scaler, g.id)
                else {
                    continue;
                };
                let p = image.placement;
                if p.width == 0 || p.height == 0 {
                    self.atlas.map.insert(key, Stamp::default());
                    continue;
                }
                let Some(s) = self.atlas.add(key, p.width, p.height, p.left, p.top) else {
                    continue;
                };
                self.uploads.push((s.rect, image.data));
                s
            };
            self.stamp(stamp, gx.floor(), gy, color);
        }
    }
}

#[cfg(test)]
#[test]
fn greek_fonts_cover_the_readings() {
    let canvas = Canvas::new().unwrap();
    let mut chars = std::collections::HashSet::new();
    for name in ["nestle", "dodson"] {
        let file = if name == "dodson" {
            "entries"
        } else {
            "sections"
        };
        let content =
            std::fs::read_to_string(format!("data/library/{name}.losbook/{file}.tsv")).unwrap();
        chars.extend(content.chars().filter(|&c| !c.is_ascii()));
    }
    for f in [Face::Roman, Face::RomanBold] {
        let map = canvas.fonts[f.for_text("ἀρχῇ") as usize].get().charmap();
        for &c in &chars {
            assert_ne!(map.map(c), 0, "Missing {c}");
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn system_fallback_shapes_mixed_script_without_missing_glyphs() {
    let mut c = Canvas::new().unwrap();
    for sample in [
        "日本語",
        "ภาษาไทย",
        "العربية",
        "עברית",
        "בְּרֵאשִׁ֖ית",
        "Գիրք",
        "धर्मक्षेत्रे",
        "𓀀𓂋",
        "中文",
        "English · 日本語 · العربية",
    ] {
        let glyphs = c.shaped(Face::Roman, 18., sample);
        assert!(
            !glyphs.is_empty() && glyphs.iter().all(|(_, g)| g.id != 0),
            "{sample}"
        );
        assert!(c.width(Face::Roman, 18., sample) > 0.);
    }
}
