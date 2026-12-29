//! What must stay as it is for each released set. The JavaScript and Python tests have the same values. If one of these
//! fails, people would get another face than the one they have: change the code back, not the value. A new set adds a line.
use crate::tables::{BLOCKS, CHANCES};
use crate::{Block, Peek, DEFAULT_SET};
use alloc::format;

struct Released {
    layout: u64,
    step: usize,
    pictures: u64,
    all: u64,
    numbers: u64,
}

const RELEASED: [Released; 1] = [Released {
    layout: 0xa003_9249_7171_179d,
    step: 5003,
    pictures: 0xf8ff_752f_c65a_49ea,
    all: 0x50be_fda7_c739_8df1,
    numbers: 0xb109_ddb6_fad3_ee21,
}];

/// FNV-1a, 64-bit, over whole numbers.
fn fnv(values: impl IntoIterator<Item = u32>) -> u64 {
    values.into_iter().fold(0xcbf2_9ce4_8422_2325, |h, v| {
        (h ^ u64::from(v)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn sets() -> impl Iterator<Item = (u32, Released)> {
    (1..).zip(RELEASED)
}

fn blocks_of(set: u32) -> impl Iterator<Item = &'static Block> {
    BLOCKS.iter().filter(move |block| block.set == set)
}

#[test]
fn chances_and_blocks_never_change() {
    for (set, released) in sets() {
        let chances = CHANCES[set as usize - 1].iter();
        let blocks = blocks_of(set).flat_map(|b| {
            let [pose, wear, head, eyes] = b.parts.map(|part| part as u32);
            let numbers = [b.start, b.faces, b.first_pair, b.pairs, b.named];
            [b.kind as u32, pose, wear, head, eyes, b.stars]
                .into_iter()
                .chain(numbers)
        });
        let layout = fnv(chances.copied().chain(blocks));
        assert_eq!(layout, released.layout, "set {set}: {layout:016x}");
    }
}

fn digest_of(numbers: impl Iterator<Item = u32>) -> u64 {
    fnv(numbers.flat_map(|n| {
        let pixels = Peek::from_number(n).unwrap().pixels();
        let digest = fnv(pixels.map(|[r, g, b, _]| u32::from_be_bytes([0, r, g, b])));
        [(digest >> 32) as u32, digest as u32]
    }))
}

/// Up to 300 faces of every block, spread over all its faces and pairs, and others in each block.
#[test]
fn pictures_never_change() {
    for (set, released) in sets() {
        let mine = (0..).zip(BLOCKS.iter()).filter(|(_, b)| b.set == set);
        let pictures = digest_of(mine.flat_map(|(at, b)| {
            (0..b.faces.min(300)).map(move |i| {
                let face = (i + at * 300) * 3001 % b.faces;
                b.start + (i + at) % b.pairs * b.faces + face
            })
        }));
        assert_eq!(pictures, released.pictures, "set {set}: {pictures:016x}");
    }
}

/// Every face once, but at most 50,000 of a block, and then every so many numbers, over all the
/// pairs.
#[test]
#[ignore = "only in the full check"]
fn no_picture_ever_changes_with_many_more_of_them() {
    for (set, released) in sets() {
        let first = blocks_of(set).next().unwrap().start;
        let last = blocks_of(set).last().unwrap();
        let faces = blocks_of(set).flat_map(|b| {
            (b.start..b.start + b.faces).step_by(b.faces.div_ceil(50_000) as usize | 1)
        });
        let spread = (first..last.start + last.faces * last.pairs).step_by(released.step);
        let all = digest_of(faces.chain(spread));
        assert_eq!(all, released.all, "set {set}: {all:016x}");
    }
}

#[test]
fn names_and_ids_get_the_same_peek_forever() {
    for (set, released) in sets() {
        let numbers = fnv((0..10_000).flat_map(|id| {
            let name = Peek::of_set(&format!("user{id}@example.com"), set);
            [name, Peek::from_id_of_set(id, set)].map(|peek| peek.unwrap().number())
        }));
        assert_eq!(numbers, released.numbers, "set {set}: {numbers:016x}");
    }
}

#[test]
fn without_a_set_it_is_set_1_until_a_new_major_version() {
    assert_eq!(DEFAULT_SET, 1);
    for id in 0..10_000 {
        let name = format!("user{id}");
        assert_eq!(Some(Peek::of(&name)), Peek::of_set(&name, 1));
        assert_eq!(Some(Peek::from_id(id)), Peek::from_id_of_set(id, 1));
        let next = |peek: Peek| peek.next_free(|p| p == peek);
        let other = |peek: Peek| peek.candidates_of_set(1).unwrap().nth(1);
        assert_eq!(next(Peek::of(&name)), other(Peek::of(&name)));
    }
}
