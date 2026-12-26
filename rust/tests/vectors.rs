//! The same checks as js/test, on the same file: spec/vectors.json.
use peeks::{motion, pairs, Edge, Part, Peek, Svg, COUNT, EYES, HEADS, POSES, RANKS, SCHEME, WEAR};
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};

#[derive(Deserialize)]
struct Vectors {
    scheme: String,
    count: u32,
    sample: String,
    inputs: Vec<Input>,
    ids: Vec<(u64, u32)>,
    pictures: Vec<Picture>,
    svg: Vec<SvgCase>,
    scaled: Vec<Scaled>,
    next: Vec<Next>,
    motion: Motion,
}

#[derive(Deserialize)]
struct Motion {
    timing: BTreeMap<String, f64>,
    edges: String,
    frames: Vec<Frame>,
    digest: String,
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
    number: u32,
}

#[derive(Deserialize)]
struct Picture {
    number: u32,
    pose: String,
    wear: String,
    head: String,
    eyes: String,
    wears: Option<String>,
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
    tried: usize,
    last: u32,
    offers: Vec<(usize, u32)>,
}

/// Peeks with the same colours.
fn faces() -> u32 {
    COUNT / pairs().len() as u32
}

fn vectors() -> Vectors {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../spec/vectors.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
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
    assert_eq!((v.scheme.as_str(), v.count), (SCHEME, COUNT));
    for case in v.inputs {
        let p = Peek::of(&case.input.repeat(case.repeat.unwrap_or(1)));
        assert_eq!(p.number(), case.number, "{}", case.note);
    }
}

#[test]
fn ids_that_count_up() {
    for (id, number) in vectors().ids {
        assert_eq!(Peek::from_id(id).number(), number, "id {id}");
    }
}

#[test]
fn one_picture_of_every_kind_with_its_parts_stars_and_rank() {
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

#[test]
fn order_of_free_numbers_to_the_very_last_one() {
    for case in vectors().next {
        let mut seen = vec![false; COUNT as usize];
        let mut offers = case.offers.iter().peekable();
        let (mut tried, mut last) = (0, None::<u32>);
        let hair: Vec<_> = pairs().map(|p| p.hair).collect();
        let ranks: Vec<_> = (0..faces()).map(|n| peek(n).rank()).collect();
        let about = |n: u32| {
            (
                n % faces(),
                ranks[(n % faces()) as usize],
                hair[(n / faces()) as usize],
            )
        };
        for p in peek(case.number).candidates() {
            assert!(!std::mem::replace(&mut seen[p.number() as usize], true));
            if let Some((_, n)) = offers.next_if(|(i, _)| *i == tried) {
                assert_eq!(p.number(), *n, "offer {tried} after {}", case.number);
            }
            // Every step within a rank changes the face and the hair.
            if let Some(before) = last {
                let ((face, rank, hair), now) = (about(before), about(p.number()));
                assert!(rank != now.1 || (face != now.0 && hair != now.2));
            }
            (tried, last) = (tried + 1, Some(p.number()));
        }
        assert_eq!(offers.next(), None);
        assert_eq!((tried, last), (case.tried, Some(case.last)));
    }
}

#[test]
fn next_free_moves_up_when_a_rank_is_full() {
    let p = Peek::of("mia@example.com");
    assert_eq!(p.next_free(|_| false), Some(p));
    assert_ne!(p.next_free(|q| q == p), Some(p));
    assert_eq!(p.next_free(|_| true), None);
    for rank in 0..RANKS.len() {
        let p = (0..faces()).map(peek).find(|p| p.rank() == rank).unwrap();
        let next = |full: std::ops::RangeInclusive<usize>| {
            p.next_free(|q| full.contains(&q.rank())).unwrap().rank()
        };
        assert_eq!(next(rank..=rank), if rank < 4 { rank + 1 } else { 3 });
        if rank > 0 {
            assert_eq!(next(rank..=4), rank - 1);
        }
    }
}

/// Every Peek there is, split over the processor cores.
#[test]
fn all_peeks_look_different_and_show_both_their_colours() {
    let pairs: Vec<_> = pairs().collect();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get() as u32);
    let mut digests: Vec<u64> = std::thread::scope(|scope| {
        let check = |n: u32| {
            let (p, pixels) = (peek(n), peek(n).pixels());
            let pair = pairs[p.pair() as usize];
            for [r, g, b] in [pair.hair, pair.face] {
                assert!(pixels.contains(&[r, g, b, 255]), "Peek {n}");
            }
            fnv(colours(pixels))
        };
        let work: Vec<_> = (0..threads)
            .map(|t| scope.spawn(move || (t..COUNT).step_by(threads as usize).map(check).collect()))
            .collect();
        let parts = work
            .into_iter()
            .flat_map(|w| -> Vec<u64> { w.join().unwrap() });
        parts.collect()
    });
    digests.sort_unstable();
    digests.dedup();
    assert_eq!(digests.len(), COUNT as usize);
}

/// The same sample as js/test/helpers.js.
#[test]
fn a_digest_of_every_face_matches_the_other_language() {
    let (faces, pairs) = (faces(), pairs().len() as u32);
    let spread = (0..pairs).flat_map(|p| (p..faces).step_by(421).map(move |f| p * faces + f));
    let digests = (0..faces)
        .chain(spread)
        .map(|n| fnv(colours(peek(n).pixels())));
    assert_eq!(fnv_of(digests), vectors().sample);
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
    let edges = fnv((0..faces()).map(|n| peek(n).edge() as u32));
    assert_eq!(format!("{edges:016x}"), v.motion.edges);
    for case in v.motion.frames {
        let p = peek(case.number);
        assert_eq!(format!("{:?}", p.edge()).to_lowercase(), case.edge);
        let expected = drawn(&case.rows, &case.key);
        assert_eq!(colours(p.frame(case.offset)).as_slice(), expected);
    }
    let digests = v
        .pictures
        .iter()
        .flat_map(|case| (-14..=14).map(|offset| fnv(colours(peek(case.number).frame(offset)))));
    assert_eq!(fnv_of(digests), v.motion.digest);
    for far in [i32::MIN, i32::MAX] {
        assert_eq!(peek(0).frame(far), peek(0).frame(far.signum() * 12));
    }
    assert_eq!(peek(0).edge(), Edge::Bottom);
}

#[test]
fn changing_colours_keeps_the_face_and_the_rank() {
    let p = Peek::of("mia@example.com");
    let q = p.with_pair(90).unwrap();
    assert_eq!(q.pair(), 90);
    assert!((0..faces()).all(|n| peek(n).with_pair(90).unwrap().rank() == peek(n).rank()));
    assert_eq!(p.number() % faces(), q.number() % faces());
    assert_eq!(q.with_pair(p.pair()), Some(p));
    assert_eq!(p.with_pair(pairs().len() as u32), None);
    assert_eq!(Peek::from_number(COUNT), None);
}

const SIGN_UPS: u32 = 200_000;

fn sign_ups() -> impl Iterator<Item = Peek> {
    (0..SIGN_UPS).map(|i| Peek::of(&format!("user{i}@example.com")))
}

/// Fails if the counts are further from the shares than chance explains.
fn fits(what: &str, counts: &[u32], shares: &[f64]) {
    let all = f64::from(counts.iter().sum::<u32>());
    let whole = shares.iter().sum::<f64>();
    let chi: f64 = counts
        .iter()
        .zip(shares)
        .map(|(&count, &share)| {
            let expected = all * share / whole;
            (f64::from(count) - expected).powi(2) / expected
        })
        .sum();
    // Distance from the chi-squared mean in standard deviations.
    let free = (counts.len() - 1) as f64;
    let z = (chi - free) / (2.0 * free).sqrt();
    assert!(z < 4.0, "{what}: z = {z}");
}

#[test]
fn inputs_get_parts_and_ranks_at_the_promised_odds_and_light_pairs_evenly() {
    let mut ranks = [0; RANKS.len()];
    let mut by_pair = vec![0; pairs().filter(|p| !p.dark).count()];
    let mut parts = Vec::new();
    for p in sign_ups() {
        ranks[p.rank()] += 1;
        by_pair[p.pair() as usize] += 1; // out of range if a dark pair is given
        parts.push(p.parts());
    }
    fits("ranks", &ranks, &RANKS.map(|r| r.chance));
    fits("colour pairs", &by_pair, &vec![1.0; by_pair.len()]);
    let check = |what, list: &[Part], mine: Vec<&Part>| {
        let count = |part| mine.iter().filter(|&&p| p == part).count() as u32;
        let shares: Vec<f64> = list.iter().map(|part| part.chance.into()).collect();
        fits(what, &list.iter().map(count).collect::<Vec<_>>(), &shares);
    };
    check("pose", &POSES, parts.iter().map(|p| p.pose).collect());
    check("wear", &WEAR, parts.iter().map(|p| p.wear).collect());
    // Head and eyes sometimes give way to the others, so look where they are free.
    parts.retain(|p| (p.pose, p.wear) == (&POSES[0], &WEAR[0]));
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
    assert!(moved > 1000, "the run must really have had clashes");
}

/// Every full block of 10,000 before a rank runs out.
#[test]
fn ids_that_count_up_never_share_and_get_the_exact_ranks() {
    let mut taken = vec![false; COUNT as usize];
    let blocks = RANKS.iter().map(|r| f64::from(r.room) / r.chance / 10.0);
    let blocks = blocks.fold(f64::MAX, f64::min) as u64;
    for block in 0..blocks {
        let mut counts = [0; RANKS.len()];
        for id in block * 10_000..(block + 1) * 10_000 {
            let p = Peek::from_id(id);
            assert!(!std::mem::replace(&mut taken[p.number() as usize], true));
            counts[p.rank()] += 1;
        }
        for (count, rank) in counts.into_iter().zip(&RANKS) {
            assert!((f64::from(count) - rank.chance * 10.0).abs() < 1.0);
        }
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
