//! A little pixel face for every person, made from their email or user id.
#![cfg_attr(not(feature = "png"), no_std)]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod draw;
mod free;
mod ids;
pub mod motion;
#[cfg(feature = "png")]
mod png;
mod svg;
#[rustfmt::skip]
mod tables;
mod text;

pub use motion::Edge;
pub use svg::Svg;
use tables::{ACCESSORIES, COLOURS, FACES, KINDS, LIGHT_PAIRS, PAIR_COUNT};
pub use tables::{EYES, HEADS, POSES, RANKS, WEAR};

/// The drawing scheme of this crate. Later ones will get new names.
pub const SCHEME: &str = "v1";

/// How many different Peeks there are. Valid numbers are `0..COUNT`.
pub const COUNT: u32 = PAIR_COUNT * FACES;

/// Every face with the same parts and the same accessory.
struct Kind {
    /// Positions in [`POSES`], [`WEAR`], [`HEADS`] and [`EYES`].
    parts: [usize; 4],
    /// Position in [`ACCESSORIES`].
    accessory: Option<usize>,
    /// The first face of this kind, and how many it has.
    start: u32,
    size: u32,
}

impl Kind {
    const fn new(parts: [usize; 4], accessory: Option<usize>, start: u32, size: u32) -> Self {
        Self {
            parts,
            accessory,
            start,
            size,
        }
    }

    fn stars(&self) -> u32 {
        let [pose, wear, head, eyes] = self.parts;
        POSES[pose].stars + WEAR[wear].stars + HEADS[head].stars + EYES[eyes].stars
    }

    fn rank(&self) -> usize {
        match self.stars() {
            stars @ 0..=2 => stars as usize,
            3 | 4 => 3,
            _ => 4,
        }
    }
}

/// Something a Peek can wear.
struct Accessory {
    name: &'static str,
    /// The whole picture. A dot shows what is below it, and a letter is a colour of its own.
    picture: &'static [u8; 144],
    /// The picture for stepping in, if that is another one.
    stepping: Option<&'static [u8; 144]>,
    /// For each variant, the tracks that give the letters their colours.
    variants: &'static [&'static [usize]],
}

/// The colour of one letter in every pair.
struct Track {
    colours: &'static [u32],
    /// Which of the colours each pair takes, counting from the character 0. Empty if there is one.
    pairs: &'static [u8],
}

/// One choice for a part of a Peek. See [`Parts`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Part {
    /// For people to read. It may be renamed, so compare positions in the lists, not names.
    pub name: &'static str,
    /// Chances out of 1,000 that a text rolls it. A few combinations do not exist, and then one
    /// part gives way.
    pub chance: u32,
    /// What it adds to the stars of a Peek.
    pub stars: u32,
}

/// The four parts a Peek is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Parts {
    /// One of [`POSES`].
    pub pose: &'static Part,
    /// One of [`WEAR`].
    pub wear: &'static Part,
    /// One of [`HEADS`].
    pub head: &'static Part,
    /// One of [`EYES`].
    pub eyes: &'static Part,
}

/// How rare a Peek is. See [`RANKS`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Rank {
    /// For people to read. It may be renamed, so compare positions in [`RANKS`], not names.
    pub name: &'static str,
    /// Chances out of 1,000 that a text gets this rank.
    pub chance: f64,
    /// How many Peeks of this rank can be given out: every face in every light colour pair.
    pub room: u32,
}

/// Two colours a person can choose. See [`pairs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pair {
    /// Red, green and blue of the hair, which is also the background.
    pub hair: [u8; 3],
    /// Red, green and blue of the face.
    pub face: [u8; 3],
    /// Dark faces are never given by name, only chosen.
    pub dark: bool,
}

/// Every colour pair a person can choose from. The position in this list is the pair's index.
pub fn pairs() -> impl ExactSizeIterator<Item = Pair> {
    COLOURS.iter().enumerate().map(|(i, c)| Pair {
        hair: rgb(c[0]),
        face: rgb(c[1]),
        dark: i >= LIGHT_PAIRS as usize,
    })
}

/// One Peek, held as its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Peek(u32);

impl Peek {
    /// The Peek with this number, or `None` if the number is not below [`COUNT`].
    pub const fn from_number(number: u32) -> Option<Self> {
        if number < COUNT {
            Some(Self(number))
        } else {
            None
        }
    }

    /// The number to store.
    pub const fn number(self) -> u32 {
        self.0
    }

    /// Which colour pair this Peek has, as a position in [`pairs`].
    pub const fn pair(self) -> u32 {
        self.0 / FACES
    }

    fn kind(self) -> &'static Kind {
        let face = self.0 % FACES;
        &KINDS[KINDS.partition_point(|kind| kind.start <= face) - 1]
    }

    /// The four parts this Peek is made of. Colours do not matter.
    pub fn parts(self) -> Parts {
        let [pose, wear, head, eyes] = self.kind().parts;
        Parts {
            pose: &POSES[pose],
            wear: &WEAR[wear],
            head: &HEADS[head],
            eyes: &EYES[eyes],
        }
    }

    /// What this Peek wears, for example `"crown"`. Colours do not matter.
    pub fn wears(self) -> Option<&'static str> {
        self.kind().accessory.map(|i| ACCESSORIES[i].name)
    }

    /// How many stars this Peek has: those of its four parts together. Colours do not matter.
    pub fn stars(self) -> u32 {
        self.kind().stars()
    }

    /// Which rank this Peek has, as a position in [`RANKS`]. It follows from the stars.
    pub fn rank(self) -> usize {
        self.kind().rank()
    }

    /// The same face, and so the same rank, in another colour pair, or `None` if there is no such
    /// pair. Somebody else can have it already, so check that first if nobody may share.
    pub const fn with_pair(self, pair: u32) -> Option<Self> {
        if pair < PAIR_COUNT {
            Some(Self(pair * FACES + self.0 % FACES))
        } else {
            None
        }
    }
}

fn rgb(colour: u32) -> [u8; 3] {
    let [_, r, g, b] = colour.to_be_bytes();
    [r, g, b]
}

fn rgba(colour: u32) -> [u8; 4] {
    let [r, g, b] = rgb(colour);
    [r, g, b, 255]
}
