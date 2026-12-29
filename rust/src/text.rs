//! From a text to a number.
use crate::tables::{BLOCKS, CHANCES, SALT};
use crate::{sets, Block, Peek, DEFAULT_SET};

impl Peek {
    /// The Peek for an email, user id or any other text, from [`DEFAULT_SET`].
    ///
    /// Spaces and line breaks at the ends are ignored, and so is the case of letters. Nothing else
    /// is changed.
    pub fn of(input: &str) -> Self {
        choose(input, DEFAULT_SET)
    }

    /// The same, with the designs of this set and the ones before it. A text always gives the same
    /// Peek for the same set. `None` if there is no such set.
    pub fn of_set(input: &str, set: u32) -> Option<Self> {
        sets::exists(set).then(|| choose(input, set))
    }
}

fn choose(input: &str, set: u32) -> Peek {
    // The spaces that JavaScript trims. Rust's list has U+0085 where that one has U+FEFF.
    let space = |c: char| c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}');
    let mut roll = Roller::new(&input.trim_matches(space).to_lowercase());
    let kind = Kind::at(set, roll.next() % 10_000);
    // 53 bits, far more than there are Peeks.
    let high = u64::from(roll.next() % 0x20_0000) << 32;
    kind.peek(((high + u64::from(roll.next())) % u64::from(kind.room())) as u32)
}

/// One kind of Peek, with the designs of a set and the ones before it.
pub(crate) struct Kind {
    set: u32,
    /// Position in the chances of the set.
    pub kind: usize,
    pub chance: u32,
    /// What was left of the place.
    pub place: u32,
}

impl Kind {
    /// The kind at a place from 0 up to 10,000, by the chances of the set.
    pub fn at(set: u32, mut place: u32) -> Self {
        let chances = CHANCES[set as usize - 1];
        let mut kind = 0;
        while place >= chances[kind] {
            place -= chances[kind];
            kind += 1;
        }
        let chance = chances[kind];
        Self {
            set,
            kind,
            chance,
            place,
        }
    }

    fn blocks(&self) -> impl Iterator<Item = &'static Block> + '_ {
        BLOCKS
            .iter()
            .filter(|b| b.kind == self.kind && b.set <= self.set)
    }

    /// How many Peeks there are to choose from: every face in every light pair.
    pub fn room(&self) -> u32 {
        self.blocks().map(|b| b.faces * b.named).sum()
    }

    /// One of those.
    pub fn peek(&self, mut i: u32) -> Peek {
        for block in self.blocks() {
            if i < block.faces * block.named {
                return Peek(block.start + i);
            }
            i -= block.faces * block.named;
        }
        unreachable!("the number is below the room")
    }
}

/// Rolls numbers from a text. All arithmetic is on 32 bits: a byte-wise hash into four words, then
/// the sfc32 generator.
struct Roller([u32; 4]);

impl Roller {
    fn new(text: &str) -> Self {
        let [mut a, mut b, mut c, mut d] = [0xdead_beef_u32, 0x41c6_ce57, 0x9e37_79b9, 0x85eb_ca6b];
        for byte in SALT.bytes().chain(text.bytes()).map(u32::from) {
            a = (a ^ byte).wrapping_mul(0x9e37_79b1);
            b = (b ^ byte).wrapping_mul(0x5f35_6495);
            c = (c ^ byte).wrapping_mul(0x38b3_4ae5);
            d = (d ^ byte).wrapping_mul(0xa1e3_8b93);
            a ^= b >> 13;
            b ^= c >> 11;
            c ^= d >> 15;
            d ^= a >> 12;
        }
        let mut roller = Self([a, b, c, d]);
        for _ in 0..16 {
            roller.next();
        }
        roller
    }

    fn next(&mut self) -> u32 {
        let [a, b, c, d] = self.0;
        let t = a.wrapping_add(b).wrapping_add(d);
        self.0 = [
            b ^ (b >> 9),
            c.wrapping_add(c << 3),
            c.rotate_left(21).wrapping_add(t),
            d.wrapping_add(1),
        ];
        t
    }
}
