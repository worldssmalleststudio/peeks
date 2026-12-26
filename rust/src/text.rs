//! From a text to a number.
use crate::tables::{EYES, FACES, HEADS, KINDS, LIGHT_PAIRS, POSES, SALT, WEAR};
use crate::{Part, Peek};

impl Peek {
    /// The Peek for an email, user id or any other text.
    ///
    /// Spaces and line breaks at the ends are ignored, and so is the case of letters. Nothing else
    /// is changed.
    pub fn of(input: &str) -> Self {
        // The spaces that JavaScript trims. Rust's list has U+0085 where that one has U+FEFF.
        let space = |c: char| c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}');
        let mut roll = Roller::new(&input.trim_matches(space).to_lowercase());
        let mut choose = |list: &[Part]| {
            let mut left = roll.next(1000);
            let mut i = 0;
            while left >= list[i].chance {
                left -= list[i].chance;
                i += 1;
            }
            i
        };
        let (pose, wear) = (choose(&POSES), choose(&WEAR));
        let (mut head, mut eyes) = (choose(&HEADS), choose(&EYES));
        if wear == 1 {
            head = 0; // small things need flat hair
        }
        if wear == 0 && (pose == 1 || pose == 2) {
            head = 1; // something has to show which way is up
        }
        if eyes == 2 && (head == 1 || pose == 3) {
            eyes = 0; // Boom needs flat hair and room
        }
        if wear == 2 && head == 1 {
            eyes = 0; // only glasses go with ears, and they hide the eyes
        }
        // They are in the order of their parts.
        let parts = [pose, wear, head, eyes];
        let first = KINDS.partition_point(|kind| kind.parts < parts);
        let count = KINDS.partition_point(|kind| kind.parts <= parts) - first;
        let kind = &KINDS[first + roll.next(count as u32) as usize];
        // 53 bits, far more than there are Peeks.
        let high = u64::from(roll.next(0x20_0000)) << 32;
        let i = (high + u64::from(roll.next(u32::MAX))) % u64::from(kind.size * LIGHT_PAIRS);
        let i = i as u32;
        Self(i % LIGHT_PAIRS * FACES + kind.start + i / LIGHT_PAIRS)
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
}
