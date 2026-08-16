//! The three-slot button label bar along the bottom of the screen.
//!
//! The badge has three buttons and no other input, so every screen has to say what they do
//! right now. Menus and lists have always drawn this bar; modals did not, which made a modal
//! the one screen where the buttons were unlabelled guesswork.

use core::fmt::Write;

use blitstr2::GlyphStyle;

use crate::minigfx::*;
use crate::service::api::Gid;
use crate::service::gfx::Gfx;

/// Height of the bar, in pixels. Matches the 14px Departure Mono cell.
pub const LABEL_BAR_H: isize = 14;

/// Label the three buttons, left to right. `None` leaves a slot blank.
///
/// One TextView per slot, not one row of padded columns. A single `"{:<6}{:^6}{:>6}"` row is
/// 18 monospace cells - 126px on a 128px panel. That fits on paper, but with 2px of slack the
/// typesetter wrapped the trailing column onto a second line, and this bar is one line tall,
/// so the RIGHT label silently vanished. Independent boxes cannot push each other off the
/// edge, and a label too wide for its own slot truncates visibly instead of disappearing.
pub fn button_labels(
    gfx: &Gfx,
    screen: Point,
    style: GlyphStyle,
    left: Option<&str>,
    middle: Option<&str>,
    right: Option<&str>,
) {
    let third = screen.x / 3;
    for (slot, label) in [left, middle, right].iter().enumerate() {
        let Some(text) = label else { continue };
        let x0 = slot as isize * third;
        // the last slot absorbs the rounding remainder rather than clipping
        let x1 = if slot == 2 { screen.x } else { x0 + third };
        let mut tv = TextView::new(
            Gid::dummy(),
            TextBounds::CenteredTop(Rectangle::new(
                Point::new(x0, screen.y - LABEL_BAR_H),
                Point::new(x1, screen.y),
            )),
        );
        tv.style = style;
        tv.draw_border = false;
        tv.invert = true;
        tv.margin = Point::new(0, 1);
        tv.ellipsis = true;
        write!(tv, "{}", text).ok();
        gfx.draw_textview(&mut tv).ok();
    }
}
