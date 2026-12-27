// SPDX-License-Identifier: MPL-2.0
//! Skin-specific drawing. Layout and hit targets stay in logical Desk coordinates.
use crate::paint::{Canvas, Grain, Rect};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Skin {
    #[default]
    DarkLeather,
    SlateLeather,
    LightOak,
    Scholar,
}

pub const WARM: u32 = 0xeae4d9;
pub const COOL: u32 = 0xe7e9ec;
pub const SAND: u32 = 0xe4d6bf;
pub const INK: u32 = 0x24201e;
pub const BLUE: u32 = 0x344e79;
pub const RED: u32 = 0x883832;
pub const LINE: u32 = 0xccc1b2;
pub const PAPER: u32 = 0xfffcf6;

impl Skin {
    pub fn color(self, scholar: u32) -> u32 {
        match self {
            Self::DarkLeather => 0x513830,
            Self::SlateLeather => 0x405357,
            Self::LightOak => 0xc4a382,
            Self::Scholar => scholar,
        }
    }
    pub fn desk(self, c: &mut Canvas, bg: u32) {
        let grain = match self {
            Self::DarkLeather | Self::SlateLeather => Grain::Leather,
            Self::LightOak => Grain::Oak,
            Self::Scholar => Grain::Plain,
        };
        c.background(self.color(bg), grain)
    }
    pub fn page(self, c: &mut Canvas, r: Rect, active: bool) {
        let Rect(x, y, w, h) = r;
        match self {
            Self::Scholar => {
                c.fill(Rect(x - 1., y - 1., w + 2., h + 2.), 0., 0xdcd6cd);
                c.fill(r, 0., 0xfffefc);
            }
            Self::DarkLeather | Self::SlateLeather | Self::LightOak => {
                c.shadow(
                    Rect(x + 1., y + 7., w, h),
                    7.,
                    8.,
                    if active { 0.31 } else { 0.23 },
                );
                c.shadow(Rect(x, y + 3., w, h), 7., 2., 0.32);
                c.fill(Rect(x - 3., y - 2., w + 5., h + 6.), 7., 0x733732);
                c.fill(Rect(x + 1., y - 1., w + 1., h + 3.), 6., 0xba9271);
                for n in (0..=2).rev() {
                    let d = n as f32 * 1.5;
                    c.fill(Rect(x + 2., y, w - 6. + d, h - 2. + d), 5., 0xcdbda5);
                    c.fill(Rect(x + 2., y, w - 6. + d, h - 3. + d), 5., PAPER);
                }
                c.fill(Rect(x + 5., y + 2., 1., h - 7.), 0., 0xf0e4d5);
            }
        }
    }
    pub fn slip(self, c: &mut Canvas, Rect(x, y, w, h): Rect) {
        match self {
            Self::Scholar => {
                c.fill(Rect(x, y, w, h), 0., 0xfaf3da);
                c.fill(Rect(x, y, 1., h), 0., BLUE);
            }
            Self::DarkLeather | Self::SlateLeather | Self::LightOak => {
                c.shadow(Rect(x + 1., y + 3., w, h), 1., 3., 0.3);
                c.fill(Rect(x, y, w, h), 1., 0xfff2c7);
                c.fill(Rect(x + 2., y + 1., w - 4., 1.), 0., 0xfff9e4);
            }
        }
    }
    pub fn paperclip(self, c: &mut Canvas, area: Rect) {
        let path = "M18 9L15 18A5 5 0 0 1 5.5 15L9.3 4A3.5 3.5 0 0 1 16 6.2L12.2 17A2 2 0 0 1 8.4 15.7L11.5 7";
        let (x, y) = (area.0 + 2., area.1);
        if self != Self::Scholar {
            c.icon(path, x, y + 1., 26., 2.8, 0xc4b49d);
        }
        c.icon(path, x, y, 26., 1.8, 0x595e67);
    }
    pub fn popup(self, c: &mut Canvas, r: Rect) {
        let Rect(x, y, w, h) = r;
        if self != Self::Scholar {
            c.shadow(Rect(x, y + 5., w, h), 3., 9., 0.32)
        }
        c.fill(Rect(x - 1., y - 1., w + 2., h + 2.), 0., LINE);
        c.fill(r, 0., PAPER);
    }
}
