#![doc = include_str!("../README.md")]
#![cfg_attr(not(feature = "png"), no_std)]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod draw;
mod free;
mod ids;
mod marks;
pub mod motion;
#[cfg(feature = "png")]
mod png;
#[cfg(test)]
mod released;
mod sets;
mod svg;
#[rustfmt::skip]
mod tables;
mod text;

pub use motion::Edge;
pub use sets::set_for;
pub use svg::Svg;
use tables::{ACCESSORIES, BLOCKS, COLOURS, DYED, DYED_PAIRS, TAPES};
pub use tables::{EYES, HEADS, POSES, RANKS, WEAR};

/// How many sets of designs there are. Every release of new designs adds one.
pub const NEWEST_SET: u32 = tables::NEWEST_SET;

/// The set of designs that [`Peek::of`] uses. It stays the same until a new major version.
pub const DEFAULT_SET: u32 = tables::DEFAULT_SET;

/// How many squares a Peek is wide and high. [`Peek::pixels`] and [`Peek::frame`] give that many rows
/// of that many pixels.
pub const GRID: usize = 12;

/// How many different Peeks there are. Valid numbers are `0..COUNT`.
pub const COUNT: u32 = tables::COUNT;

/// One drawing in a range of colour pairs. A number in it is
/// `start + (pair - first_pair) * faces + face`.
struct Block {
    /// The release of designs that it came with.
    set: u32,
    /// Position in the chances of a set. All faces of a kind are equally likely, and have the same
    /// rank.
    kind: usize,
    /// Positions in [`POSES`], [`WEAR`], [`HEADS`] and [`EYES`].
    parts: [usize; 4],
    extra: Extra,
    stars: u32,
    /// The first number of this block, and how many faces it has.
    start: u32,
    faces: u32,
    /// The first colour pair, how many there are, and how many of those can be given by name.
    /// For dyed hair, a position in [`DYED_PAIRS`]. See [`Block::pair_at`].
    first_pair: u32,
    pairs: u32,
    named: u32,
}

/// What else there is to see besides the parts.
#[derive(Clone, Copy, PartialEq)]
enum Extra {
    Nothing,
    CatMouth,
    /// Position in [`DYED`].
    Dyed(usize),
    /// Position in [`TAPES`].
    Tape(usize),
    /// Position in [`ACCESSORIES`].
    Accessory(usize),
}

/// Tape in the hair. It also comes mirrored, together with the haircut.
struct Tape {
    name: &'static str,
    /// How many colours it has.
    colours: usize,
    /// The rows, on the left side. A dot shows what is below, and A to D are its colours.
    picture: &'static [&'static [u8]],
}

impl Block {
    fn rank(&self) -> usize {
        match self.stars {
            stars @ 0..=2 => stars as usize,
            3 | 4 => 3,
            _ => 4,
        }
    }

    /// The colour pair at a position in its range. Dyed hair only comes in some pairs, so its
    /// blocks count the places in a list of those.
    fn pair_at(&self, i: u32) -> u32 {
        let place = self.first_pair + i;
        match self.extra {
            Extra::Dyed(_) => DYED_PAIRS[place as usize].0,
            _ => place,
        }
    }

    /// The blocks with the same drawing. New colours for an old drawing are a block of their own.
    /// Dyed hair with one bright colour has fewer dyes, and so fewer faces, than with others, and it
    /// stays among its own.
    fn same_drawing(&self) -> impl Iterator<Item = &'static Block> {
        let (parts, extra, faces) = (self.parts, self.extra, self.faces);
        let same = move |b: &&Block| b.parts == parts && b.extra == extra && b.faces == faces;
        BLOCKS.iter().filter(same)
    }
}

/// A way over all Peeks of one set, kind and range of colours, in which every step changes the
/// face and the hair.
struct Walk {
    set: u32,
    kind: usize,
    first_pair: u32,
    pairs: u32,
    pair_step: u32,
    faces: u32,
    face_step: u32,
}

/// Something a Peek can wear.
struct Accessory {
    name: &'static str,
    over: Over,
    /// The whole picture. A dot shows what is below it, and a letter is a colour of its own.
    picture: &'static [u8; 144],
    /// The picture for stepping in, if that is another one.
    stepping: Option<&'static [u8; 144]>,
    /// For each variant, the tracks that give the letters their colours.
    variants: &'static [&'static [usize]],
}

/// A tear or a sticker. SPEC.md says where its picture goes.
struct Mark {
    name: &'static str,
    /// The position in [`EYES`].
    eyes: usize,
    /// If it needs a head with only hair.
    hair: bool,
    column: usize,
    /// If it moves with the eyes: 0 is no, 1 with their gap, and 2 also with how wide they are.
    follows: usize,
    /// The row it starts in, counted from the first below the eyes, and the last and the first one it may
    /// start in.
    row: i32,
    lowest: i32,
    highest: i32,
    /// The choices of sides: 0 both, 1 left, 2 right.
    sides: &'static [u8],
    /// The rows, as they are on the left. A dot shows what is below, and A to C are its colours.
    picture: &'static [&'static [u8]],
    looks: &'static [[u8; 4]],
    /// For each variant, the tracks that give the letters their colours.
    variants: &'static [&'static [usize]],
}

/// What a thing to wear hides of the face.
#[derive(Clone, Copy, PartialEq)]
enum Over {
    Nothing,
    /// The eyes, and a smile below is crooked.
    CrookedGlasses,
    /// The eyes.
    Glasses,
    /// One eye.
    EyePatch,
    /// All but the face, with hair below its edge.
    Hood,
    /// All but the face.
    Ghost,
}

/// The colour of one letter in every pair.
struct Track {
    colours: &'static [u32],
    /// Which of the colours each pair takes, counting from the character 0. Empty if there is one.
    pairs: &'static [u8],
}

/// One choice for a part of a Peek. See [`Parts`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Part {
    /// For people to read. It may be renamed, so compare positions in the lists, not names.
    pub name: &'static str,
    /// Chances out of 1,000 that a text gets it, in [`DEFAULT_SET`]. It is 0 for what only later
    /// sets have.
    pub chance: f64,
    /// What it adds to the stars of a Peek.
    pub stars: u32,
}

/// The four parts a Peek is made of.
#[derive(Clone, Copy, Debug, PartialEq)]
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
    /// Chances out of 1,000 that a text gets this rank, in [`DEFAULT_SET`].
    pub chance: f64,
    /// How many Peeks of this rank [`DEFAULT_SET`] can give out: every face in every light colour
    /// pair.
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
    COLOURS.iter().map(|&[hair, face, ink, ..]| Pair {
        hair: rgb(hair),
        face: rgb(face),
        // A dark face has ink in the colour of its hair.
        dark: ink == hair,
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

    fn block(self) -> &'static Block {
        &BLOCKS[BLOCKS.partition_point(|block| block.start <= self.0) - 1]
    }

    /// The block, the position of the pair in it, and the position of the face in it.
    fn place(self) -> (&'static Block, u32, u32) {
        let block = self.block();
        let i = self.0 - block.start;
        (block, i / block.faces, i % block.faces)
    }

    /// Which colour pair this Peek has, as a position in [`pairs`].
    pub fn pair(self) -> u32 {
        let (block, pair, _) = self.place();
        block.pair_at(pair)
    }

    /// All the colour pairs this face comes in, as positions in [`pairs`].
    pub fn pairs(self) -> impl Iterator<Item = u32> {
        let blocks = self.block().same_drawing();
        blocks.flat_map(|b| (0..b.pairs).map(|i| b.pair_at(i)))
    }

    /// The four parts this Peek is made of. Colours do not matter.
    pub fn parts(self) -> Parts {
        let [pose, wear, head, eyes] = self.block().parts;
        Parts {
            pose: &POSES[pose],
            wear: &WEAR[wear],
            head: &HEADS[head],
            eyes: &EYES[eyes],
        }
    }

    /// What this Peek wears, for example `"crown"`, or how its hair is dyed or taped. If it is neither, what
    /// [`Peek::on_face`] says. Colours do not matter.
    pub fn wears(self) -> Option<&'static str> {
        match self.block().extra {
            Extra::Accessory(i) => Some(ACCESSORIES[i].name),
            Extra::Dyed(i) => Some(DYED[i].0),
            Extra::Tape(i) => Some(TAPES[i].name),
            _ => self.on_face(),
        }
    }

    /// The tears, the sticker or the muffler on the face, for example `"big tear"`. Colours do not matter.
    pub fn on_face(self) -> Option<&'static str> {
        let (block, _, face) = self.place();
        let choices = marks::count(block);
        if choices == 0 {
            return None;
        }
        // It is the highest digit of the face.
        let choice = face as usize / (block.faces as usize / choices);
        Some(marks::choose(block.parts[3], choice).mark.name)
    }

    /// How many stars this Peek has. Colours do not matter.
    pub fn stars(self) -> u32 {
        self.block().stars
    }

    /// Which rank this Peek has, as a position in [`RANKS`]. It follows from the stars.
    pub fn rank(self) -> usize {
        self.block().rank()
    }

    /// The same face, and so the same rank, in another colour pair, or `None` if it is not one of
    /// [`Peek::pairs`]. Somebody else can have it already, so check that first if nobody may share.
    pub fn with_pair(self, pair: u32) -> Option<Self> {
        let (own, _, face) = self.place();
        own.same_drawing().find_map(|b| {
            let place = (0..b.pairs).find(|&i| b.pair_at(i) == pair)?;
            Some(Self(b.start + place * b.faces + face))
        })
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
