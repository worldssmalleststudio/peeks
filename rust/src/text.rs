//! From a text to a number.
use crate::tables::{BLOCKS, CHANCES, SALT};
use crate::{sets, Peek, DEFAULT_SET};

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
    let [pose, wear, mut head, mut eyes] =
        CHANCES[set as usize - 1].map(|chances| roll.choose(chances.iter().copied()));
    if head > 1 && (pose != 0 || wear != 0 || eyes == 2) {
        head = 0; // dyed hair and tape are for a Peek that wears nothing and just looks in
    }
    if wear == 1 {
        head = 0; // small things need flat hair
    }
    if wear == 0 && (pose == 1 || pose == 2) {
        head = 1; // something has to show which way is up
    }
    if eyes == 2 && (head == 1 || pose == 3) {
        eyes = 0; // Boom needs flat hair and room
    }
    if eyes == 3 && pose == 3 {
        eyes = 0; // and UwU needs room
    }
    if wear == 2 && head == 1 {
        eyes = 0; // only glasses go with ears, and they hide the eyes
    }
    if eyes > 3 && pose > 0 {
        eyes = 0; // tears, stickers and mufflers are for a Peek that just looks in
    }
    let parts = [pose, wear, head, eyes];
    let fits = (1..=set).flat_map(|set| {
        let mine = &BLOCKS[BLOCKS.partition_point(|b| b.set < set)..];
        // Within a set, the blocks with the same parts are next to each other.
        let first = mine.iter().position(|b| b.set == set && b.parts == parts);
        let rest = mine[first.unwrap_or(mine.len())..].iter();
        rest.take_while(move |b| b.set == set && b.parts == parts)
    });
    let i = roll.choose(fits.clone().map(|b| b.weight));
    let block = { fits }.nth(i).expect("some block has these parts");
    // 53 bits, far more than there are Peeks.
    let high = u64::from(roll.next(0x20_0000)) << 32;
    let i = (high + u64::from(roll.next(u32::MAX))) % u64::from(block.faces * block.named);
    Peek(block.start + i as u32)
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
            roller.next(1);
        }
        roller
    }

    /// A number from 0 up to `count`, not including it.
    fn next(&mut self, count: u32) -> u32 {
        let [a, b, c, d] = self.0;
        let t = a.wrapping_add(b).wrapping_add(d);
        self.0 = [
            b ^ (b >> 9),
            c.wrapping_add(c << 3),
            c.rotate_left(21).wrapping_add(t),
            d.wrapping_add(1),
        ];
        t % count
    }
    /// The position of the first item that is more than what is left of a roll.
    fn choose(&mut self, chances: impl Iterator<Item = u32> + Clone) -> usize {
        let mut left = self.next(chances.clone().sum());
        let mut passed = |&chance: &u32| {
            let passed = left >= chance;
            left = left.wrapping_sub(chance);
            passed
        };
        chances.take_while(|chance| passed(chance)).count()
    }
}
