//! How the web package moves a Peek, for apps that want the same.
//!
//! The offset is the one [`Peek::frame`] takes. It only changes in whole pixels: round it, and draw
//! again when it changes.
use crate::draw::enlarge;
use crate::tables::COLOURS;
use crate::{rgba, Peek, GRID};
use alloc::vec::Vec;

/// At this offset only hair is left.
pub const HIDDEN: i32 = GRID as i32;
/// Sliding in takes this many milliseconds, and [`SLIDE_MS_PER_PIXEL`] more for every pixel.
///
/// [`slide`] gives the offset.
pub const SLIDE_MS: u32 = 170;
/// See [`SLIDE_MS`].
pub const SLIDE_MS_PER_PIXEL: u32 = 24;
/// How far it shoots past its place on the way in.
pub const SLIDE_OVERSHOOT: f64 = 2.1;
/// Going back behind the edge. With `t` going from 0 to 1, the offset is `12 * t * t`.
pub const DUCK_MS: u32 = 150;
/// A hop has offset -1 for the first half of this, and 0 for the other. [`hop`] gives the offset.
pub const HOP_MS: u32 = 260;

/// The offset of a Peek that slides in, so many milliseconds after it started at the offset `from`,
/// which is usually [`HIDDEN`]. It goes a little below 0 on the way, so 0 alone does not mean that
/// it is over. That is after `SLIDE_MS + from * SLIDE_MS_PER_PIXEL` milliseconds.
pub fn slide(from: i32, ms: u32) -> i32 {
    let total = f64::from(SLIDE_MS) + f64::from(from) * f64::from(SLIDE_MS_PER_PIXEL);
    let ms = f64::from(ms);
    if ms >= total {
        return 0;
    }
    let (u, s) = (ms / total - 1.0, SLIDE_OVERSHOOT);
    round(-f64::from(from) * ((s + 1.0) * u * u * u + s * u * u))
}

/// The offset of a Peek that hops, so many milliseconds after it started. It rests at 0 after half
/// of [`HOP_MS`].
pub fn hop(ms: u32) -> i32 {
    if ms < HOP_MS / 2 {
        -1
    } else {
        0
    }
}

/// To the nearest whole number, and up from the middle, as in JavaScript. `f64::round` needs std.
fn round(value: f64) -> i32 {
    let up = value + 0.5;
    let whole = up as i32; // towards 0
    if f64::from(whole) > up {
        whole - 1
    } else {
        whole
    }
}

/// The edge of the picture that a Peek comes in from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum Edge {
    Bottom,
    Top,
    Left,
    Right,
}

impl Peek {
    /// Which edge this Peek comes in from. Colours do not matter.
    pub fn edge(self) -> Edge {
        let (block, _, digits) = self.place();
        // The side is the lowest digit of a turned face, and the mirror the highest of one stepping in.
        match block.parts[0] {
            0 => Edge::Bottom,
            1 => [Edge::Left, Edge::Right][digits as usize % 2],
            2 => Edge::Top,
            _ if digits < block.faces / 2 => Edge::Left,
            _ => Edge::Right,
        }
    }

    /// One frame of a moving Peek, like [`Peek::pixels`]. The offset is how many pixels it is behind
    /// its edge: 0 is the finished picture, 12 is only hair, and below 0 it leans further in. See
    /// [the module](self) for the timing.
    ///
    /// The Peek already moves in from its own [`Peek::edge`] here. Do not move the picture as well.
    pub fn frame(self, offset: i32) -> [[u8; 4]; 144] {
        let pixels = self.pixels();
        let hair = rgba(COLOURS[self.pair() as usize][0]);
        let offset = offset.clamp(-HIDDEN, HIDDEN);
        let (dx, dy) = match self.edge() {
            Edge::Bottom => (0, -offset),
            Edge::Top => (0, offset),
            Edge::Left => (offset, 0),
            Edge::Right => (-offset, 0),
        };
        core::array::from_fn(|i| {
            let (x, y) = ((i % GRID) as i32 + dx, (i / GRID) as i32 + dy);
            // Further in than its place, the row at the edge goes on.
            let last = GRID as i32 - 1;
            let (inside_x, inside_y) = (x.clamp(0, last), y.clamp(0, last));
            if offset > 0 && (x, y) != (inside_x, inside_y) {
                hair
            } else {
                pixels[inside_y as usize * GRID + inside_x as usize]
            }
        })
    }

    /// [`Peek::frame`] as RGBA bytes, `size` pixels wide and high. The sizes are as for
    /// [`Peek::rgba`], and offset 0 gives the same picture.
    pub fn frame_rgba(self, offset: i32, size: u32) -> Vec<u8> {
        enlarge(&self.frame(offset), size)
    }
}
