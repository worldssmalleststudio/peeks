//! The next free Peek.
use crate::tables::{BLOCKS, RANKS, WALKS};
use crate::{sets, Block, Peek, Walk, DEFAULT_SET};
use alloc::vec::Vec;

impl Peek {
    /// The first free Peek, starting with this one. After that it goes through all the light Peeks
    /// of the same kind, for example everything small to wear, and then through the rest of the
    /// rank. Each one it tries has another face and another hair colour than the one before. Only when the whole rank is taken does it move up to the next rank with room,
    /// and down when there is nothing left above. Never offers a dark pair, except this Peek
    /// itself. `None` if all are taken.
    ///
    /// The designs are those of [`DEFAULT_SET`]. For another set, search through
    /// [`Peek::candidates_of_set`].
    ///
    /// This is a suggestion, not a reservation. Two people signing up together can be offered
    /// the same number, so put a unique column in your database and call this again if the
    /// insert fails. If your check is async or can fail, loop over [`Peek::candidates`].
    pub fn next_free(self, mut is_taken: impl FnMut(Peek) -> bool) -> Option<Self> {
        self.candidates().find(|&peek| !is_taken(peek))
    }

    /// The Peeks that [`Peek::next_free`] tries, in order.
    pub fn candidates(self) -> impl Iterator<Item = Peek> {
        self.walk(DEFAULT_SET)
    }

    /// The same, with the designs of this set and the ones before it. If this Peek itself is from a
    /// later set, that one counts. `None` if there is no such set.
    pub fn candidates_of_set(self, set: u32) -> Option<impl Iterator<Item = Peek>> {
        sets::exists(set).then(|| self.walk(set))
    }

    fn walk(self, set: u32) -> impl Iterator<Item = Peek> {
        let (own, mut pair, face) = self.place();
        let (rank, newest) = (own.rank(), own.set.max(set));
        let is_home = |walk: &&Walk| {
            (walk.set, walk.kind, walk.first_pair, walk.pairs)
                == (own.set, own.kind, own.first_pair, own.named)
        };
        let home = WALKS.iter().find(is_home).expect("each block has a walk");
        let before = home.blocks().take_while(|block| block.start < own.start);
        let mut first = face + before.map(|block| block.faces).sum::<u32>();
        let dark = (pair >= own.named).then_some(self);
        if dark.is_some() {
            // It is no part of the walk, so what follows it is already the next step.
            pair += home.pair_step;
            first += home.face_step;
        }
        let ranks = (rank..RANKS.len()).chain((0..rank).rev());
        let others = ranks
            .flat_map(move |rank| {
                WALKS
                    .iter()
                    .filter(move |w| w.rank() == rank && w.set <= newest)
            })
            .filter(move |&walk| !core::ptr::eq(walk, home));
        let walks = core::iter::once(home).chain(others);
        dark.into_iter().chain(walks.flat_map(move |walk| {
            let blocks: Vec<_> = walk.blocks().collect();
            // Once around the pairs with every start: each face meets each pair once. Going back a
            // start, not forward, also changes the face when there are only two pairs.
            (0..walk.faces * walk.pairs).map(move |k| {
                let (round, i) = (k / walk.pairs, k % walk.pairs);
                let steps = u64::from(walk.faces - round + i) * u64::from(walk.face_step);
                let position = (u64::from(first) + steps) % u64::from(walk.faces);
                let pair = (pair + i * walk.pair_step) % walk.pairs;
                number_at(blocks.iter().copied(), position as u32, pair)
            })
        }))
    }
}

impl Walk {
    /// All Peeks of a kind have the same rank.
    fn rank(&self) -> usize {
        self.blocks().next().expect("a walk has blocks").rank()
    }

    /// The blocks it goes over, in the order of their numbers.
    fn blocks(&self) -> impl Iterator<Item = &'static Block> + '_ {
        let mine = |b: &&Block| {
            (b.set, b.kind, b.first_pair, b.named)
                == (self.set, self.kind, self.first_pair, self.pairs)
        };
        BLOCKS.iter().filter(mine)
    }
}

/// The Peek at a position among the faces of these blocks, in one of their pairs.
fn number_at(
    blocks: impl IntoIterator<Item = &'static Block>,
    mut position: u32,
    pair: u32,
) -> Peek {
    for block in blocks {
        if position < block.faces {
            return Peek(block.start + pair * block.faces + position);
        }
        position -= block.faces;
    }
    unreachable!("the position is below the number of faces")
}
