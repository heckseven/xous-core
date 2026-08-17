//! The three-slot button label bar along the bottom of the screen.
//!
//! The badge has three buttons and no other input, so every screen has to say what they do
//! right now.

use core::fmt::Write;
use core::sync::atomic::{AtomicUsize, Ordering};

use blitstr2::GlyphStyle;

use crate::minigfx::*;
use crate::service::api::Gid;
use crate::service::gfx::Gfx;

/// Height of the bar, in pixels. Matches the 14px Departure Mono cell.
pub const LABEL_BAR_H: isize = 14;

/// Slack around each label, in pixels.
///
/// A box sized to exactly `chars * cell` still overran: the server insets by its own margins
/// on top of ours, so the text spilled past a box that was, on paper, precisely the right
/// size - and spilling means an ellipsis. Rounding the cell up was not enough on its own
/// because the error is a fixed inset, not a per-character one.
const PAD: isize = 4;

/// Width of one character cell, measured once from the graphics server and cached.
///
/// The font's tables say every glyph is 7px, so 128px "obviously" holds 18 characters. The
/// server disagrees - it lays out fewer - and every time that assumption has been trusted the
/// result has been text that silently disappears. The tables are not the authority on what
/// fits; the component that lays the text out is, so it gets asked.
///
/// Cached with the style it was measured for, so a second style cannot silently inherit the
/// first one's answer.
pub fn cell_width(gfx: &Gfx, style: GlyphStyle) -> isize {
    static MEASURED: AtomicUsize = AtomicUsize::new(0);
    let key = style as usize + 1;

    let cached = MEASURED.load(Ordering::Relaxed);
    if cached >> 16 == key {
        return (cached & 0xffff) as isize;
    }
    const PROBE: isize = 8;
    let mut tv = TextView::new(Gid::dummy(), TextBounds::GrowableFromTl(Point::new(0, 0), 512));
    tv.style = style;
    tv.draw_border = false;
    tv.margin = Point::new(0, 0);
    let _ = write!(tv, "MMMMMMMM");
    let measured = if gfx.bounds_compute_textview(&mut tv).is_ok() {
        tv.bounds_computed.map(|b| b.br.x - b.tl.x).unwrap_or(0)
    } else {
        0
    };
    // Round up: a cell that is really 7.5px wide must be budgeted as 8, or the last character
    // of every string falls off the end.
    let cell = if measured > 0 { (measured + PROBE - 1) / PROBE } else { 7 };
    log::info!("measured cell width {}px ({}px for {} chars)", cell, measured, PROBE);
    MEASURED.store((key << 16) | cell as usize, Ordering::Relaxed);
    cell
}

/// Shorten `text` to at most `cells` characters, marking the cut.
fn clamp(text: &str, cells: isize) -> String {
    let cells = cells.max(1) as usize;
    if text.chars().count() <= cells {
        return text.to_string();
    }
    text.chars().take(cells.saturating_sub(1)).chain(core::iter::once('\u{2026}')).collect()
}

/// Label the three buttons, left to right. `None` leaves a slot blank.
///
/// Each label is given a box the size of the label, not a fixed third of the panel. Thirds
/// were the durable bug here: a 42px slot holds five or six cells depending on what the
/// server decides a cell is, so "select" fit on paper and overran in practice - and an
/// overrunning TextView is dropped outright rather than clipped, so the RIGHT label simply
/// was not drawn. That failure is invisible in code review and looks like a rendering fault
/// on hardware, and it has now been found twice.
///
/// So: measure the cell, size each box to its own text, pin LEFT to the left edge and RIGHT
/// to the right edge, and centre MIDDLE in what is left. If the three genuinely cannot fit,
/// they are shortened with an ellipsis - visibly wrong beats silently absent.
pub fn button_labels(
    gfx: &Gfx,
    screen: Point,
    style: GlyphStyle,
    left: Option<&str>,
    middle: Option<&str>,
    right: Option<&str>,
) {
    let cell = cell_width(gfx, style);
    // the slack has to come out of the budget too, or the labels stop being truncated and
    // start overlapping instead, which is worse
    let capacity = ((screen.x - PAD * 3) / cell).max(1);

    // one blank cell between neighbours so the labels do not read as one word
    let gaps = [left, middle, right].iter().filter(|l| l.is_some()).count() as isize - 1;
    let want: isize =
        [left, middle, right].iter().flatten().map(|s| s.chars().count() as isize).sum();

    // If they do not all fit, take the space out of the longest one. Shortening the longest
    // keeps the short labels ("back") intact, and those are the ones carrying navigation.
    let mut budget = [
        left.map(|s| s.chars().count() as isize).unwrap_or(0),
        middle.map(|s| s.chars().count() as isize).unwrap_or(0),
        right.map(|s| s.chars().count() as isize).unwrap_or(0),
    ];
    let mut over = want + gaps.max(0) - capacity;
    if over > 0 {
        log::warn!("button bar wants {} cells, panel holds {}", want + gaps.max(0), capacity);
        while over > 0 {
            let longest = budget.iter().enumerate().max_by_key(|(_, n)| **n).map(|(i, _)| i);
            match longest {
                Some(i) if budget[i] > 1 => {
                    budget[i] -= 1;
                    over -= 1;
                }
                _ => break,
            }
        }
    }

    let y0 = screen.y - LABEL_BAR_H;
    let texts = [
        left.map(|s| clamp(s, budget[0])),
        middle.map(|s| clamp(s, budget[1])),
        right.map(|s| clamp(s, budget[2])),
    ];
    let widths: [isize; 3] =
        [0, 1, 2].map(|i| texts[i].as_ref().map(|s| s.chars().count() as isize * cell).unwrap_or(0));

    for (slot, text) in texts.iter().enumerate() {
        let Some(text) = text else { continue };
        let w = widths[slot] + PAD;
        // LEFT pinned left, RIGHT pinned right, MIDDLE centred between them
        let x0 = match slot {
            0 => 0,
            2 => screen.x - w,
            _ => (screen.x - w) / 2,
        }
        .max(0);
        let mut tv = TextView::new(
            Gid::dummy(),
            TextBounds::BoundingBox(Rectangle::new(
                Point::new(x0, y0),
                Point::new((x0 + w).min(screen.x), screen.y),
            )),
        );
        tv.style = style;
        tv.draw_border = false;
        tv.invert = true;
        tv.margin = Point::new(0, 1);
        // a box sized to its own text should never overrun; if it does, show the damage
        tv.ellipsis = true;
        write!(tv, "{}", text).ok();
        gfx.draw_textview(&mut tv).ok();
    }
}
