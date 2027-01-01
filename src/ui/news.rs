// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::desk::news::Bulletin;

impl Ui<'_> {
    pub(super) fn news(
        &mut self,
        feed: &Bulletin,
        win: &Window,
        r: Rect,
        active: bool,
        focus: bool,
    ) -> f32 {
        let Rect(x, y, w, h) = r;
        let hover = self.hit(r, Raise);
        self.skin.page(self.c, r, active);
        self.hit(Rect(x, y, w, 39.), Move);
        let (l, right, cy) = (x + 22., x + w - 22., y + 20.);
        self.type_buttons(l + 6., cy, win.zoom);
        self.c
            .center(Italic, 16., x + w * 0.5, cy + 6., self.name(News), INK);
        if feed.loading() {
            self.c.icon(REFRESH, right - 69., cy - 8., 16., 1.5, LINE);
        } else {
            self.button(RefreshNews, right - 61., cy, REFRESH);
        }
        self.button(Focus, right - 32., cy, FULL);
        self.button(Close, right - 3., cy, CLOSE);
        self.c.fill(Rect(l, y + 39., right - l, 1.), 0., LINE);
        let body = Rect(l, y + 46., right - l, h - 62.);
        let size = 16. + win.zoom as f32;
        let top = body.1 - win.scroll;
        let mut line = top + 6.;
        self.c.clip(body);
        if feed.offline {
            self.c.text(
                UiFont,
                12.,
                l,
                line + 12.,
                self.t(
                    "Showing saved news · Refresh unavailable",
                    "Gespeicherte Nachrichten · Keine Verbindung",
                    "Nūntiī servātī",
                ),
                FAINT,
            );
            line += 24.;
        }
        for (index, p) in feed.posts.iter().enumerate() {
            if index > 0 {
                self.c.fill(Rect(l, line, body.2, 1.), 0., LINE);
                line += 15.;
            }
            self.c.text(
                UiFont,
                12.,
                l,
                line + 12.,
                &format!("{}   ·   {}", p.date, p.category),
                RED,
            );
            line += 21.;
            let start = line;
            let title_size = size + 2.;
            let pad = if p.action.is_some() { 22. } else { 0. };
            let bold = 0..p.title.len();
            line = wrap_words(
                self.c,
                &p.title,
                Rect(l, line + title_size, body.2 - pad, title_size),
                if p.action.is_some() { BLUE } else { INK },
                LineStyle {
                    bold: std::slice::from_ref(&bold),
                    offset: 0,
                },
                |_, _, _| false,
            ) - title_size
                + 6.;
            if p.action.is_some() {
                let hot = self.clipped_hit(
                    Rect(l, start, body.2, line - start),
                    body,
                    NewsLink(index, None),
                );
                self.c.icon(
                    "M5 19L19 5M6 5H19V18",
                    right - 16.,
                    start + 3.,
                    16.,
                    1.7,
                    if hot { RED } else { BLUE },
                );
            }
            line = wrapped(self.c, &p.body, l, line + size, body.2, size, INK) - size + 6.;
            if !p.editions.is_empty() {
                let expanded = feed.expanded == Some(index);
                let row = Rect(l, line, body.2, 30.);
                if self.clipped_hit(row, body, NewsList(index)) {
                    self.c.fill(row, 0., SELECT)
                }
                self.c.icon(
                    if expanded { CHEV } else { AHEAD },
                    l,
                    line + 7.,
                    16.,
                    1.6,
                    BLUE,
                );
                let label = self.t("Library additions", "Neue Ausgaben", "Ēditiōnēs novae");
                self.c.text(
                    UiFont,
                    14.,
                    l + 22.,
                    line + 20.,
                    &format!("{label} ({})", p.editions.len()),
                    BLUE,
                );
                line += 30.;
                if expanded {
                    let mut last = "";
                    for (i, e) in p.editions.iter().enumerate() {
                        if last != e.language {
                            last = &e.language;
                            self.c.text(UiFont, 13., l + 8., line + 20., last, RED);
                            line += 27.;
                        }
                        let start = line;
                        line = wrapped(
                            self.c,
                            &e.title,
                            l + 20.,
                            line + size + 2.,
                            body.2 - 24.,
                            size,
                            BLUE,
                        ) - size
                            + 6.;
                        if self.clipped_hit(
                            Rect(l, start, body.2, line - start),
                            body,
                            NewsLink(index, Some(i)),
                        ) {
                            self.c.fill(Rect(l + 7., start, 2., line - start), 0., RED);
                        }
                    }
                }
            }
            line += 12.;
        }
        self.c.unclip();
        let limit = (line - top - body.3).max(0.);
        if limit > 0. {
            let thumb = (body.3 * body.3 / (body.3 + limit)).max(12.);
            self.c.fill(
                Rect(
                    x + w - 12.,
                    body.1 + (body.3 - thumb) * win.scroll / limit,
                    2.,
                    thumb,
                ),
                0.,
                0xb8afa4,
            );
        }
        if !focus {
            self.hit(Rect(x + w - 19., y + h - 19., 19., 19.), Resize);
            if hover {
                self.c.icon(GRIP, x + w - 20., y + h - 20., 13., 1.3, FAINT);
            }
        }
        limit
    }
}
