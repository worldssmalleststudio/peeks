//! Tears, stickers and mufflers.
use crate::tables::MARKS;
use crate::{Block, Extra, Mark};

/// A tear, a sticker or a muffler on one face.
pub(crate) struct Chosen {
    pub mark: &'static Mark,
    /// Eyes, gap, cheeks and mouth.
    pub look: [usize; 4],
    /// The tracks of its colours.
    pub tracks: &'static [usize],
    /// 0 is both, 1 left and 2 right.
    pub side: u8,
}

fn count_of(mark: &Mark) -> usize {
    mark.looks.len() * mark.variants.len() * mark.sides.len()
}

/// How many choices a block has. Some need a head with only hair.
pub(crate) fn count(block: &Block) -> usize {
    let [_, _, head, eyes] = block.parts;
    let only_hair = matches!(head, 0 | 2) && !matches!(block.extra, Extra::Accessory(_));
    let marks = MARKS.iter().filter(|mark| mark.eyes == eyes);
    marks
        .filter(|mark| only_hair || !mark.hair)
        .map(count_of)
        .sum()
}

/// One of those choices.
pub(crate) fn choose(eyes: usize, mut choice: usize) -> Chosen {
    for mark in MARKS.iter().filter(|mark| mark.eyes == eyes) {
        let count = count_of(mark);
        if choice < count {
            let (look, rest) = (choice % mark.looks.len(), choice / mark.looks.len());
            return Chosen {
                mark,
                look: mark.looks[look].map(usize::from),
                tracks: mark.variants[rest % mark.variants.len()],
                side: mark.sides[rest / mark.variants.len()],
            };
        }
        choice -= count;
    }
    unreachable!("the choice is below the count")
}
