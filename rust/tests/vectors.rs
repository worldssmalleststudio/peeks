//! The same checks as js/test, on the same file: spec/vectors.json.
use peeks::{motion, pairs, set_for, Edge, Part, Peek, Svg};
use peeks::{COUNT, EYES, HEADS, NEWEST_SET, POSES, RANKS, WEAR};
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};
use std::ops::RangeInclusive;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::{fs, fs::File, io::Write, path::Path};

#[derive(Deserialize)]
struct Vectors {
    count: u32,
    inputs: Vec<Input>,
    ids: Vec<Vec<u64>>,
    pictures: Vec<Picture>,
    svg: Vec<SvgCase>,
    scaled: Vec<Scaled>,
    next: Vec<Next>,
    motion: Motion,
}

#[derive(Deserialize)]
struct Motion {
    timing: BTreeMap<String, f64>,
    slides: Vec<Slide>,
    hop: Vec<(u32, i32)>,
    edges: String,
    frames: Vec<Frame>,
    digest: String,
}

#[derive(Deserialize)]
struct Slide {
    from: i32,
    changes: Vec<(u32, i32)>,
}

#[derive(Deserialize)]
struct Frame {
    number: u32,
    edge: String,
    offset: i32,
    key: BTreeMap<char, String>,
    rows: Vec<String>,
}

#[derive(Deserialize)]
struct Input {
    note: String,
    input: String,
    repeat: Option<usize>,
    numbers: Vec<u32>,
}

#[derive(Deserialize)]
struct Picture {
    number: u32,
    pose: String,
    wear: String,
    head: String,
    eyes: String,
    wears: Option<String>,
    #[serde(rename = "onFace")]
    on_face: Option<String>,
    stars: u32,
    rank: String,
    key: BTreeMap<char, String>,
    rows: Vec<String>,
    svg: String,
}

#[derive(Deserialize)]
struct SvgCase {
    number: u32,
    size: Option<u32>,
    title: Option<String>,
    svg: String,
}

#[derive(Deserialize)]
struct Scaled {
    number: u32,
    size: u32,
    digest: String,
}

#[derive(Deserialize)]
struct Next {
    number: u32,
    set: u32,
    limit: usize,
    last: u32,
    offers: Vec<(usize, u32)>,
}

/// Where the numbers of each design are, see spec/SPEC.md.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Tables {
    dyed_pairs: Vec<Place>,
    blocks: Vec<Block>,
    sets: Vec<Vec<u32>>,
}

/// A colour pair for dyed hair.
#[derive(Deserialize)]
struct Place {
    pair: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Block {
    set: u32,
    kind: usize,
    start: u32,
    faces: u32,
    first_pair: u32,
    pairs: u32,
    named: u32,
    dyed: Option<u32>,
}

impl Block {
    /// The colour pair at a position in its range. Dyed hair counts the places in a list of its own.
    fn pair_at(&self, places: &[Place], i: u32) -> u32 {
        let place = self.first_pair + i;
        self.dyed.map_or(place, |_| places[place as usize].pair)
    }
}

fn read<T: serde::de::DeserializeOwned>(name: &str) -> T {
    let path = format!("{}/../spec/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn vectors() -> Vectors {
    read("vectors")
}

fn blocks() -> Vec<Block> {
    read::<Tables>("tables").blocks
}

/// The faces of set 1 in their first pair, but at most about 5,000 of a block, and of both sides.
fn faces() -> impl Iterator<Item = u32> {
    let first = blocks().into_iter().filter(|b| b.set == 1);
    first.flat_map(|b| (b.start..b.start + b.faces).step_by(b.faces.div_ceil(5000) as usize | 1))
}

fn peek(n: u32) -> Peek {
    Peek::from_number(n).unwrap()
}

fn fnv(values: impl IntoIterator<Item = u32>) -> u64 {
    values.into_iter().fold(0xcbf2_9ce4_8422_2325, |h, v| {
        (h ^ u64::from(v)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn colours(pixels: [[u8; 4]; 144]) -> [u32; 144] {
    pixels.map(|[r, g, b, a]| {
        assert_eq!(a, 255);
        u32::from_be_bytes([0, r, g, b])
    })
}

/// The colours of a picture written as rows of letters.
fn drawn(rows: &[String], key: &BTreeMap<char, String>) -> Vec<u32> {
    let letters = rows.iter().flat_map(|row| row.chars());
    letters
        .map(|c| u32::from_str_radix(&key[&c], 16).unwrap())
        .collect()
}

/// One digest over other digests.
fn fnv_of(digests: impl Iterator<Item = u64>) -> String {
    let all = fnv(digests.flat_map(|d| [(d >> 32) as u32, d as u32]));
    format!("{all:016x}")
}

#[test]
fn inputs() {
    let v = vectors();
    assert_eq!(v.count, COUNT);
    for case in v.inputs {
        let input = case.input.repeat(case.repeat.unwrap_or(1));
        let numbers: Vec<_> = (1..=NEWEST_SET)
            .map(|set| Peek::of_set(&input, set).unwrap().number())
            .collect();
        assert_eq!(numbers, case.numbers, "{}", case.note);
    }
}

#[test]
fn ids_that_count_up() {
    for row in vectors().ids {
        assert_eq!(row.len() as u32, 1 + NEWEST_SET);
        for (set, &number) in (1..).zip(&row[1..]) {
            let p = Peek::from_id_of_set(row[0], set).unwrap();
            assert_eq!(u64::from(p.number()), number, "id {}", row[0]);
        }
    }
}

#[test]
fn sets_that_do_not_exist_are_refused() {
    for set in [0, NEWEST_SET + 1, u32::MAX] {
        assert_eq!(Peek::of_set("mia", set), None);
        assert_eq!(Peek::from_id_of_set(7, set), None);
        assert!(Peek::of("mia").candidates_of_set(set).is_none());
    }
}

#[test]
fn set_for_gives_the_set_an_app_had_when_somebody_joined() {
    let upgrades = ["2027-03-01", "2028-01-01"];
    assert_eq!(set_for(&"2026-12-31", &[]), 1);
    assert_eq!(set_for(&"2027-02-28", &upgrades), 1);
    assert_eq!(set_for(&"2027-03-01", &upgrades), 2);
    assert_eq!(set_for(&"2029-01-01", &upgrades), 3);
}

#[test]
fn every_number_is_a_peek_without_holes() {
    let mut end = 0;
    let places = read::<Tables>("tables").dyed_pairs;
    for b in blocks() {
        assert_eq!(b.start, end);
        assert!(b.faces > 0 && b.named > 0 && b.named <= b.pairs);
        end += b.faces * b.pairs;
        assert_eq!(peek(b.start).pair(), b.pair_at(&places, 0));
        assert_eq!(peek(end - 1).pair(), b.pair_at(&places, b.pairs - 1));
    }
    assert_eq!(end, COUNT);
    assert!(i32::try_from(COUNT).is_ok(), "it fits in a 32-bit column");
    assert_eq!(Peek::from_number(COUNT), None);
}

#[test]
fn one_picture_of_every_block_with_its_parts_stars_and_rank() {
    for case in vectors().pictures {
        let p = peek(case.number);
        let parts = p.parts();
        assert_eq!(
            [parts.pose, parts.wear, parts.head, parts.eyes].map(|part| part.name),
            [case.pose, case.wear, case.head, case.eyes]
        );
        assert_eq!(p.stars(), case.stars);
        assert_eq!(RANKS[p.rank()].name, case.rank);
        assert_eq!(p.wears(), case.wears.as_deref());
        assert_eq!(p.on_face(), case.on_face.as_deref());
        let expected = drawn(&case.rows, &case.key);
        assert_eq!(
            colours(p.pixels()).as_slice(),
            expected,
            "Peek {}",
            case.number
        );
        assert_eq!(p.svg(Svg::default()), case.svg);
    }
}

#[test]
fn svg_size_and_title() {
    for case in vectors().svg {
        let options = Svg {
            size: case.size,
            title: case.title.as_deref(),
        };
        assert_eq!(peek(case.number).svg(options), case.svg);
    }
}

#[test]
fn scaled_pixels() {
    for case in vectors().scaled {
        let digest = fnv(peek(case.number).rgba(case.size).into_iter().map(u32::from));
        assert_eq!(format!("{digest:016x}"), case.digest, "size {}", case.size);
    }
    assert!(peek(0).rgba(0).is_empty());
}

/// The first case goes past the end of its rank.
#[test]
fn order_of_free_numbers() {
    let Tables {
        blocks, dyed_pairs, ..
    } = read("tables");
    let hair: Vec<_> = pairs().map(|p| p.hair).collect();
    let about = |n: u32| {
        let b = &blocks[blocks.partition_point(|b| b.start <= n) - 1];
        let (pair, face) = ((n - b.start) / b.faces, (n - b.start) % b.faces);
        let hair = hair[b.pair_at(&dyed_pairs, pair) as usize];
        ((b.start, face), (b.set, b.kind, b.first_pair), hair)
    };
    for case in vectors().next {
        let offers: BTreeMap<_, _> = case.offers.into_iter().collect();
        let mut seen = Vec::with_capacity(case.limit);
        let mut last = None;
        let all = peek(case.number).candidates_of_set(case.set).unwrap();
        for p in all.take(case.limit) {
            let n = p.number();
            if let Some(&expected) = offers.get(&seen.len()) {
                assert_eq!(n, expected, "offer {} after {}", seen.len(), case.number);
            }
            // Every step within a set and a kind changes the face and the hair.
            let now = about(n);
            if let Some((face, walk, hair)) = last {
                assert!(walk != now.1 || (face != now.0 && hair != now.2));
            }
            last = Some(now);
            seen.push(n);
        }
        assert_eq!((seen.len(), seen.last()), (case.limit, Some(&case.last)));
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), case.limit, "nothing is offered twice");
    }
}

#[test]
fn next_free_moves_up_when_a_rank_is_full() {
    let p = Peek::of("mia@example.com");
    assert_eq!(p.next_free(|_| false), Some(p));
    assert_ne!(p.next_free(|q| q == p), Some(p));
    assert_eq!(rank_after(0, 0..=0), Some(1));
}

#[test]
#[ignore = "only in the full check"]
fn next_free_moves_down_when_everything_above_is_full() {
    for rank in 0..RANKS.len() {
        let next = if rank < 4 { rank + 1 } else { 3 };
        assert_eq!(rank_after(rank, rank..=rank), Some(next));
        assert_eq!(rank_after(rank, rank..=4), rank.checked_sub(1));
    }
}

/// The rank that somebody of a rank gets when all of these ranks are full.
fn rank_after(rank: usize, full: RangeInclusive<usize>) -> Option<usize> {
    let p = blocks()
        .iter()
        .map(|b| peek(b.start))
        .find(|p| p.rank() == rank);
    let free = p.unwrap().next_free(|q| full.contains(&q.rank()));
    free.map(Peek::rank)
}

/// Every face in one pair, and 200 more of every block over all its pairs.
#[test]
fn all_faces_look_different_and_show_both_their_colours() {
    check_looks("faces", |b| {
        let more = (1..=200).map(|i| b.start + i % b.pairs * b.faces + i * 7919 % b.faces);
        let end = b.start + b.faces;
        (b.start..end).chain(more.filter(|&n| n >= end)).collect()
    });
}

/// Every face, with a spread of its colours.
#[test]
#[ignore = "only in the full check"]
fn all_peeks_look_different_and_show_both_their_colours() {
    check_looks("peeks", |b| {
        let (first, end) = (b.start + b.faces, b.start + b.faces * b.pairs);
        let step = if b.faces < 50_000 { 1 } else { 1009 };
        (b.start..first).chain((first..end).step_by(step)).collect()
    });
}

/// Split over three threads. All digests at once would take many gigabytes of memory, so they go into 64 files by their
/// first bits. Two pictures that are the same have the same digest, and so end up in the same file.
fn check_looks(name: &str, numbers: impl Fn(&Block) -> Vec<u32> + Sync) {
    let pairs: Vec<_> = pairs().collect();
    let blocks = blocks();
    let paths: Vec<_> = (0..64)
        .map(|i| Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{i}")))
        .collect();
    let files: Vec<_> = paths
        .iter()
        .map(|path| Mutex::new(File::create(path).unwrap()))
        .collect();
    let (next, drawn) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let work = || {
        while let Some(block) = blocks.get(next.fetch_add(1, Ordering::Relaxed)) {
            let mut numbers = numbers(block);
            numbers.sort_unstable();
            numbers.dedup();
            let digest = |n| {
                let (p, pixels) = (peek(n), peek(n).pixels());
                let pair = pairs[p.pair() as usize];
                // A ghost is paler than the face of its pair.
                let face = (p.wears() != Some("ghost")).then_some(pair.face);
                for [r, g, b] in [Some(pair.hair), face].into_iter().flatten() {
                    assert!(pixels.contains(&[r, g, b, 255]), "Peek {n}");
                }
                fnv(colours(pixels))
            };
            let mut digests: Vec<u64> = numbers.into_iter().map(digest).collect();
            digests.sort_unstable();
            for share in digests.chunk_by(|a, b| a >> 58 == b >> 58) {
                let bytes: Vec<u8> = share.iter().flat_map(|d| d.to_le_bytes()).collect();
                let mut file = files[(share[0] >> 58) as usize].lock().unwrap();
                file.write_all(&bytes).unwrap();
            }
            drawn.fetch_add(digests.len(), Ordering::Relaxed);
        }
    };
    std::thread::scope(|scope| {
        for _ in 0..3 {
            scope.spawn(work);
        }
    });
    let mut compared = 0;
    for path in &paths {
        let mut digests: Vec<u64> = fs::read(path)
            .unwrap()
            .chunks_exact(8)
            .map(|d| u64::from_le_bytes(d.try_into().unwrap()))
            .collect();
        fs::remove_file(path).unwrap();
        let all = digests.len();
        digests.sort_unstable();
        digests.dedup();
        assert_eq!(digests.len(), all);
        compared += all;
    }
    assert_eq!(compared, drawn.into_inner());
}

#[test]
fn edges_frames_and_timing() {
    let v = vectors();
    let timing = [
        ("HIDDEN", motion::HIDDEN.into()),
        ("SLIDE_MS", motion::SLIDE_MS.into()),
        ("SLIDE_MS_PER_PIXEL", motion::SLIDE_MS_PER_PIXEL.into()),
        ("SLIDE_OVERSHOOT", motion::SLIDE_OVERSHOOT),
        ("DUCK_MS", motion::DUCK_MS.into()),
        ("HOP_MS", motion::HOP_MS.into()),
    ];
    let timing = timing.map(|(name, value)| (name.to_string(), value));
    assert_eq!(v.motion.timing, BTreeMap::from(timing));
    let edges = fnv(faces().map(|n| peek(n).edge() as u32));
    assert_eq!(format!("{edges:016x}"), v.motion.edges);
    for case in v.motion.frames {
        let p = peek(case.number);
        assert_eq!(format!("{:?}", p.edge()).to_lowercase(), case.edge);
        let expected = drawn(&case.rows, &case.key);
        assert_eq!(colours(p.frame(case.offset)).as_slice(), expected);
    }
    let first = v.pictures.iter().zip(blocks()).filter(|(_, b)| b.set == 1);
    let digests = first.flat_map(|(case, _)| {
        (-14..=14).map(|offset| fnv(colours(peek(case.number).frame(offset))))
    });
    assert_eq!(fnv_of(digests), v.motion.digest);
    for (offset, size) in [
        (-14, 12),
        (0, 12),
        (5, 12),
        (14, 12),
        (0, 0),
        (0, 1),
        (0, 25),
        (0, 48),
    ] {
        let p = peek(COUNT - 1);
        let enlarged = p.frame_rgba(offset, size);
        if size == 12 {
            assert_eq!(enlarged, p.frame(offset).as_flattened());
        }
        if offset == 0 {
            assert_eq!(enlarged, p.rgba(size));
        }
    }
    // Every square of a frame gets the same number of pixels.
    let (small, large) = (peek(0).frame(5), peek(0).frame_rgba(5, 36));
    for (i, pixel) in large.chunks_exact(4).enumerate() {
        assert_eq!(pixel, small[i / 36 / 3 * 12 + i % 36 / 3]);
    }
    for far in [i32::MIN, i32::MAX] {
        assert_eq!(peek(0).frame(far), peek(0).frame(far.signum() * 12));
    }
    assert_eq!(peek(0).edge(), Edge::Bottom);
}

/// When the offset changes, and what it changes to.
fn changes(offset_at: impl Fn(u32) -> i32) -> Vec<(u32, i32)> {
    let mut all: Vec<_> = (0..1000).map(|ms| (ms, offset_at(ms))).collect();
    all.dedup_by_key(|&mut (_, offset)| offset);
    all
}

#[test]
fn slides_and_hops_like_the_web_package() {
    let v = vectors().motion;
    for case in v.slides {
        assert_eq!(changes(|ms| motion::slide(case.from, ms)), case.changes);
    }
    assert_eq!(changes(motion::hop), v.hop);

    let slide = |ms| motion::slide(motion::HIDDEN, ms);
    let end = motion::SLIDE_MS + 12 * motion::SLIDE_MS_PER_PIXEL;
    assert_eq!([slide(0), slide(end), slide(u32::MAX)], [12, 0, 0]);
    assert_eq!((0..end).map(slide).min(), Some(-2), "past its place");
    assert_eq!([0, 129, 130, u32::MAX].map(motion::hop), [-1, -1, 0, 0]);
    for ms in [0, 100, u32::MAX] {
        assert_eq!(motion::slide(0, ms), 0);
        for far in [i32::MIN, i32::MAX] {
            motion::slide(far, ms); // does not panic
        }
    }
}

#[test]
fn changing_colours_keeps_the_face_and_the_rank() {
    let p = Peek::of("mia@example.com");
    let q = p.with_pair(90).unwrap();
    assert_eq!(q.pair(), 90);
    assert_eq!(q.with_pair(p.pair()), Some(p));
    assert_eq!(p.with_pair(pairs().len() as u32), None);
    for n in (0..COUNT).step_by(1009) {
        let p = peek(n);
        assert!(p.pairs().any(|pair| pair == p.pair()));
        let other = p.with_pair(p.pairs().last().unwrap()).unwrap();
        assert_eq!(
            (other.rank(), other.with_pair(p.pair())),
            (p.rank(), Some(p))
        );
    }
}

const SIGN_UPS: u32 = 200_000;

fn sign_ups() -> impl Iterator<Item = Peek> {
    (0..SIGN_UPS).map(|i| Peek::of(&format!("user{i}@example.com")))
}

/// Fails if the counts are further from the shares than chance explains.
fn fits(what: &str, counts: &[u32], shares: &[f64]) {
    // What only a later set has never comes up.
    let possible: Vec<_> = counts.iter().zip(shares).filter(|c| c.1 > &0.0).collect();
    let all = f64::from(possible.iter().map(|c| c.0).sum::<u32>());
    assert_eq!(all, f64::from(counts.iter().sum::<u32>()), "{what}");
    let whole = shares.iter().sum::<f64>();
    let chi: f64 = possible
        .iter()
        .map(|&(&count, &share)| {
            let expected = all * share / whole;
            (f64::from(count) - expected).powi(2) / expected
        })
        .sum();
    // Distance from the chi-squared mean in standard deviations.
    let free = (possible.len() - 1) as f64;
    let z = (chi - free) / (2.0 * free).sqrt();
    assert!(z < 4.0, "{what}: z = {z}");
}

#[test]
fn inputs_get_parts_and_ranks_at_the_promised_odds_and_light_pairs_evenly() {
    let blocks = blocks();
    let mut ranks = [0; RANKS.len()];
    let mut kinds = vec![0; blocks.iter().map(|b| b.kind).max().unwrap() + 1];
    let mut by_pair = vec![0; blocks[0].named as usize];
    let mut parts = Vec::new();
    for p in sign_ups() {
        ranks[p.rank()] += 1;
        let block = &blocks[blocks.partition_point(|b| b.start <= p.number()) - 1];
        kinds[block.kind] += 1;
        // Out of range if a dark or a later pair is given. Dyed hair only comes in some of them.
        by_pair[p.pair() as usize] += u32::from(block.dyed.is_none());
        parts.push(p.parts());
    }
    fits("ranks", &ranks, &RANKS.map(|r| r.chance));
    fits("colour pairs", &by_pair, &vec![1.0; by_pair.len()]);
    let tables = read::<Tables>("tables");
    let chances = tables.sets[0].iter().map(|&c| c.into());
    fits("kinds", &kinds, &chances.collect::<Vec<_>>());
    let check = |what, list: &[Part], mine: Vec<&Part>| {
        let count = |part| mine.iter().filter(|&&p| p == part).count() as u32;
        let shares: Vec<f64> = list.iter().map(|part| part.chance).collect();
        fits(what, &list.iter().map(count).collect::<Vec<_>>(), &shares);
    };
    check("pose", &POSES, parts.iter().map(|p| p.pose).collect());
    check("wear", &WEAR, parts.iter().map(|p| p.wear).collect());
    check("head", &HEADS, parts.iter().map(|p| p.head).collect());
    check("eyes", &EYES, parts.iter().map(|p| p.eyes).collect());
}

#[test]
fn nobody_shares_and_nobody_loses_their_rank() {
    let mut taken = HashSet::new();
    let mut moved = 0;
    for p in sign_ups() {
        let mine = p.next_free(|q| taken.contains(&q)).unwrap();
        assert_eq!(mine.rank(), p.rank());
        assert!(taken.insert(mine));
        moved += u32::from(mine != p);
    }
    assert_eq!(taken.len(), SIGN_UPS as usize);
    // About one pair in 135 million is a clash, so 148 are expected.
    assert!(
        (90..210).contains(&moved),
        "{moved}: the run must really have had clashes"
    );
}

#[test]
fn ids_that_count_up_never_share_and_get_the_exact_ranks() {
    check_ids(30);
}

/// Every full block of 10,000 before a kind runs out.
#[test]
#[ignore = "only in the full check"]
fn ids_that_count_up_never_share_until_a_kind_is_full() {
    let Tables { blocks, sets, .. } = read("tables");
    let full = sets[0].iter().enumerate().map(|(kind, &chance)| {
        let mine = blocks.iter().filter(|b| b.set == 1 && b.kind == kind);
        mine.map(|b| b.faces * b.named).sum::<u32>() / chance
    });
    check_ids(full.min().unwrap().into());
}

fn check_ids(blocks: u64) {
    let mut taken = HashSet::new();
    for block in 0..blocks {
        let mut counts = [0; RANKS.len()];
        for id in block * 10_000..(block + 1) * 10_000 {
            let p = Peek::from_id(id);
            assert!(taken.insert(p));
            counts[p.rank()] += 1;
        }
        assert_eq!(counts, RANKS.map(|r| (r.chance * 10.0).round() as u32));
    }
}

#[cfg(feature = "png")]
#[test]
fn png_holds_the_same_pixels() {
    for (n, size) in [(161_000, 12), (161_000, 7), (COUNT - 1, 96), (5, 1)] {
        let file = peek(n).png(size);
        let mut decoder = png::Decoder::new(std::io::Cursor::new(file));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
        let mut reader = decoder.read_info().unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut pixels).unwrap();
        assert_eq!((info.width, info.height), (size, size));
        assert_eq!(pixels, peek(n).rgba(size));
    }
    assert!(peek(0).png(0).is_empty());
}
