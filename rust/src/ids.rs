//! From an id that counts up to a number.
use crate::text::Kind;
use crate::{sets, Peek, DEFAULT_SET};

impl Peek {
    /// The Peek for a user id that counts up: 0, 1, 2 and so on. Every 10,000 ids in a row, starting
    /// from a multiple of 10,000, get each kind of Peek exactly as often as it should be. No two
    /// ids get the same Peek until all of one kind are given out. After that, ids of that kind get
    /// one that an earlier id already has.
    ///
    /// Only for ids that count up. For any other id use [`Peek::of`].
    pub fn from_id(id: u64) -> Self {
        from_id(id, DEFAULT_SET)
    }

    /// The same, with the designs of this set and the ones before it. Only ids with the same set
    /// are kept apart. `None` if there is no such set.
    pub fn from_id_of_set(id: u64, set: u32) -> Option<Self> {
        sets::exists(set).then(|| from_id(id, set))
    }
}

fn from_id(id: u64, set: u32) -> Peek {
    let block = id / 10_000;
    let slot = (id % 10_000) as u32;
    let kind = Kind::at(set, shuffle(slot, 10_000, (block as u32).wrapping_mul(8)));
    let room = kind.room();
    // Every id of this kind has its own count, and so its own place in the shuffled kind.
    let count = block * u64::from(kind.chance) + u64::from(kind.place);
    let key = (kind.kind as u32 + 1).wrapping_mul(8).wrapping_neg();
    kind.peek(shuffle((count % u64::from(room)) as u32, room, key))
}

/// Every bit of the input changes about half of the output. This is the end of MurmurHash3.
fn mix(mut h: u32) -> u32 {
    h = (h ^ (h >> 16)).wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}

/// Shuffles the numbers from 0 up to `size`, not including it, and says where `x` ends up. No two
/// end up in the same place. This is a small cipher (a Feistel network), run again until the
/// result is in range.
fn shuffle(mut x: u32, size: u32, key: u32) -> u32 {
    let bits = u32::BITS - (size - 1).leading_zeros();
    let low = bits / 2;
    let (low_mask, high_mask) = ((1 << low) - 1, (1 << (bits - low)) - 1);
    loop {
        let (mut a, mut b) = (x >> low, x & low_mask);
        for round in [1, 3] {
            a ^= mix(mix(key.wrapping_add(round)) ^ b) & high_mask;
            b ^= mix(mix(key.wrapping_add(round + 1)) ^ a) & low_mask;
        }
        x = a << low | b;
        if x < size {
            return x;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RANKS;

    #[test]
    fn a_shuffle_never_puts_two_in_the_same_place() {
        check([1, 2, 3, 10_000, RANKS[0].room]);
    }

    #[test]
    #[ignore = "only in the full check"]
    fn a_shuffle_of_any_rank_never_puts_two_in_the_same_place() {
        check(RANKS.map(|r| r.room));
    }

    fn check(sizes: [u32; 5]) {
        for size in sizes {
            let mut seen = alloc::vec![false; size as usize];
            for x in 0..size {
                let place = shuffle(x, size, 7) as usize;
                assert!(!core::mem::replace(&mut seen[place], true));
            }
        }
    }
}
