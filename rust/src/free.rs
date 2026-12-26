//! The next free Peek.
use crate::tables::{FACES, FACE_STEPS, KINDS, LIGHT_PAIRS, PAIR_STEP, RANKS};
use crate::{Kind, Peek};
use alloc::vec::Vec;

impl Peek {
    /// The first free Peek, starting with this one. After that it goes through all the light Peeks
    /// of the same rank, and each one it tries has another face and another hair colour than the
    /// one before. Only when the whole rank is taken does it move up to the next rank with room,
    /// and down when there is nothing left above. Never offers a dark pair, except this Peek
    /// itself. `None` if all are taken.
    ///
    /// This is a suggestion, not a reservation. Two people signing up together can be offered
    /// the same number, so put a unique column in your database and call this again if the
    /// insert fails. If your check is async or can fail, loop over [`Peek::candidates`].
    pub fn next_free(self, mut is_taken: impl FnMut(Peek) -> bool) -> Option<Self> {
        self.candidates().find(|&peek| !is_taken(peek))
    }

    /// The Peeks that [`Peek::next_free`] tries, in order.
    pub fn candidates(self) -> impl Iterator<Item = Peek> {
        let (own, rank, mut pair) = (self.kind(), self.rank(), self.pair());
        let before = kinds_of(rank).take_while(|kind| kind.start < own.start);
        let mut first = self.0 % FACES - own.start + before.map(|kind| kind.size).sum::<u32>();
        let dark = (pair >= LIGHT_PAIRS).then_some(self);
        if dark.is_some() {
            // It is no part of the walk, so what follows it is already the next step.
            pair += PAIR_STEP;
            first += FACE_STEPS[rank];
        }
        let ranks = (rank..RANKS.len()).chain((0..rank).rev());
        dark.into_iter().chain(ranks.flat_map(move |rank| {
            let size = RANKS[rank].room / LIGHT_PAIRS;
            let kinds: Vec<_> = kinds_of(rank).collect();
            // Once around the pairs with every start: each face meets each pair once.
            (0..RANKS[rank].room).map(move |k| {
                let (round, i) = (k / LIGHT_PAIRS, k % LIGHT_PAIRS);
                let steps = u64::from(round + i) * u64::from(FACE_STEPS[rank]);
                let position = (u64::from(first) + steps) % u64::from(size);
                let face = face_at(kinds.iter().copied(), position as u32);
                Self((pair + i * PAIR_STEP) % LIGHT_PAIRS * FACES + face)
            })
        }))
    }
}

/// The kinds of a rank, in the order of their faces.
pub(crate) fn kinds_of(rank: usize) -> impl Iterator<Item = &'static Kind> {
    KINDS.iter().filter(move |kind| kind.rank() == rank)
}

/// The face at a position among the faces of these kinds.
pub(crate) fn face_at(kinds: impl IntoIterator<Item = &'static Kind>, mut position: u32) -> u32 {
    for kind in kinds {
        if position < kind.size {
            return kind.start + position;
        }
        position -= kind.size;
    }
    unreachable!("the position is below the number of faces")
}
