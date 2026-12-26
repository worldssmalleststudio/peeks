//! From an id that counts up to a number.
use crate::free::{face_at, kinds_of};
use crate::tables::{FACES, LIGHT_PAIRS, QUOTAS, RANKS};
use crate::Peek;

impl Peek {
    /// The Peek for a user id that counts up: 0, 1, 2 and so on. No two ids get the same Peek until
    /// a rank is full, and every 10,000 ids in a row, starting from a multiple of 10,000, get each
    /// rank exactly as often as it should be. An id whose rank is full gets a Peek that an earlier
    /// id already has.
    ///
    /// Only for ids that count up. For any other id use [`Peek::of`].
    pub fn from_id(id: u64) -> Self {
        let block = id / 10_000;
        let mut place = shuffle((id % 10_000) as u32, 10_000, (block as u32).wrapping_mul(8));
        let mut rank = 0;
        while place >= QUOTAS[rank] {
            place -= QUOTAS[rank];
            rank += 1;
        }
        let room = RANKS[rank].room;
        // Every id of this rank has its own count, and so its own place in the shuffled rank.
        let count = block * u64::from(QUOTAS[rank]) + u64::from(place);
        let key = (rank as u32 + 1).wrapping_mul(8).wrapping_neg();
        let i = shuffle((count % u64::from(room)) as u32, room, key);
        Self(i % LIGHT_PAIRS * FACES + face_at(kinds_of(rank), i / LIGHT_PAIRS))
    }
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

    #[test]
    fn a_shuffle_never_puts_two_in_the_same_place() {
        for size in RANKS.iter().map(|r| r.room).chain([1, 2, 3, 10_000]) {
            let mut seen = alloc::vec![false; size as usize];
            for x in 0..size {
                let place = shuffle(x, size, 7) as usize;
                assert!(!core::mem::replace(&mut seen[place], true));
            }
        }
    }
}
