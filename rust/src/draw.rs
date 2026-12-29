//! From a number to a picture.
use crate::marks::{self, Chosen};
use crate::tables::{
    ACCESSORIES, COLOURS, COW_SPOTS, CUTS, DYED, DYED_PAIRS, DYES, EARED_HEADS, FIRST_HIGH_HEAD,
    FRINGES, HAIRCUTS, LOOKS, MAX_COLOURS, NINJA, STEP_SHAPES, TAPES, TAPE_TRACKS, TRACKS,
};
use crate::{rgba, Accessory, Extra, Over, Peek, Track, GRID};
use alloc::vec::Vec;
use core::ops::Range;

/// Eyes, gap, cheeks and mouth.
type Look = [usize; 4];

impl Peek {
    /// The picture as 12 by 12 RGBA pixels, row by row.
    pub fn pixels(self) -> [[u8; 4]; 144] {
        let (colours, cells) = self.draw();
        cells.map(|c| rgba(colours[usize::from(c)]))
    }

    /// The picture as RGBA bytes, `size` pixels wide and high.
    ///
    /// Multiples of 12 give equal squares. The result is `size * size * 4` bytes, so set a limit
    /// if the size comes from a request.
    pub fn rgba(self, size: u32) -> Vec<u8> {
        enlarge(&self.pixels(), size)
    }

    /// Draws the 144 cells, row by row. Each is an index into the colours: 0 hair, 1 face, 2 ink,
    /// 3 cheek, 4 tongue, and from 5 on the colours of the accessory or the dye, and then those
    /// of a tear, a sticker or a muffler.
    pub(crate) fn draw(self) -> ([u32; MAX_COLOURS], [u8; 144]) {
        let (block, _, face) = self.place();
        let [pose, _, head, eyes] = block.parts;
        let stepping = pose == 3;
        // Peeks with two or three stars have every fifth cut, and with more every 21st.
        let every = [1, 1, 5, 5]
            .get(block.stars as usize)
            .copied()
            .unwrap_or(21);
        let cuts = || CUTS.iter().copied().step_by(every);
        let mut cells = Cells([0; 144]);
        let mut digits = Digits(face as usize);
        let side = if pose == 1 { digits.next(2) } else { 0 };
        let mut own: &[usize] = &[];
        let mut dye = None;
        // With a tear, a sticker or a muffler, that and its look are one digit.
        let choices = marks::count(block);
        let mut mark = None;

        match block.extra {
            Extra::Accessory(i) if matches!(ACCESSORIES[i].over, Over::Hood | Over::Ghost) => {
                let Accessory {
                    picture,
                    over,
                    variants,
                    ..
                } = &ACCESSORIES[i];
                let hood = *over == Over::Hood;
                if hood {
                    // There is hair below everything on the edge of a hood, or a light tooth
                    // would run into the face.
                    let edge = &picture[4 * GRID..5 * GRID];
                    let fits = |rows: &&[u8; GRID]| {
                        let mut columns = rows.iter().zip(edge);
                        columns.all(|(&row, &letter)| row > b'5' || letter == b'a')
                    };
                    cells.body(digits.one_of(FRINGES.iter().copied().filter(fits)), 0);
                }
                own = variants[digits.next(variants.len())];
                // No cheek of a cat mouth may be in the first or the last column.
                let look = digits.look(eyes, |[_, gap, cheeks, mouth]| {
                    gap > 0 || cheeks == 0 || mouth < 5
                });
                cells.put(picture);
                cells.face([2 + look[1], 9 - look[1]], if hood { 7 } else { 5 }, look);
            }
            Extra::Accessory(i) if ACCESSORIES[i].over != Over::Nothing => {
                let glasses = &ACCESSORIES[i];
                let capped = |row: u8| row.min(b'6');
                let (picture, right, y) = match glasses.stepping {
                    Some(picture) if stepping => {
                        cells.body(&digits.pick(STEP_SHAPES[head]).map(capped), 0);
                        (picture, 7, 9)
                    }
                    _ => {
                        let shape = if head == 1 {
                            digits.pick(&EARED_HEADS)
                        } else {
                            digits.haircut(0..GRID, b'7')
                        };
                        cells.body(&shape.map(capped), 0);
                        (glasses.picture, 9, 10)
                    }
                };
                own = glasses.variants[digits.next(glasses.variants.len())];
                cells.put(picture);
                let mouth = digits.next(9) + 1; // plus 5 with cheeks, and never neither
                cells.lower_face([2, right], y, mouth / 5, mouth % 5, glasses.over);
                if glasses.over == Over::EyePatch && digits.next(2) == 1 {
                    cells.mirror();
                }
            }
            Extra::Accessory(i) => {
                let ninja = i == NINJA;
                cells.body(
                    if ninja {
                        CUTS[0]
                    } else {
                        digits.one_of(cuts())
                    },
                    0,
                );
                let variants = ACCESSORIES[i].variants;
                own = variants[digits.next(variants.len())];
                let look = if choices > 0 {
                    mark.insert(marks::choose(eyes, digits.next(choices))).look
                } else {
                    digits.look(eyes, |[_, gap, cheeks, mouth]| {
                        if ninja {
                            cheeks == 0 && mouth == 1 // only the eyes show, so one of each is enough
                        } else {
                            !stepping || gap > 0 // two columns will be outside the picture
                        }
                    })
                };
                let [eyes, gap, ..] = look;
                cells.put(ACCESSORIES[i].picture);
                let columns = [2 + gap, 9 - gap];
                if ninja {
                    cells.face(columns, 6, [eyes, gap, 0, 0]);
                } else {
                    cells.face(columns, 7, look);
                }
                if let Some(mark) = &mark {
                    cells.mark(mark, 7, own.len() as u8);
                }
                if stepping {
                    for row in cells.0.chunks_exact_mut(GRID) {
                        row.copy_within(2.., 0);
                        row[10..].fill(0);
                    }
                    cells.set(9, 5, 0);
                }
            }
            Extra::Nothing if stepping => {
                let shape = digits.pick(STEP_SHAPES[head]);
                let eyes = digits.pick([&[0, 1, 2][..], &[4, 5]][eyes]);
                let mouth = digits.pick(&[1, 3, 4]);
                let (cheeks, down) = (digits.next(2), digits.next(2));
                cells.body(shape, down as i32);
                cells.face([2, 7], 5 + down, [eyes, 0, cheeks, mouth]);
            }
            Extra::Tape(i) => {
                let tape = &TAPES[i];
                let mirrored = digits.next(2) == 1;
                let first = digits.next(4);
                own = &TAPE_TRACKS[first..first + tape.colours];
                // There has to be hair below all of the tape.
                let fits = |rows: &&[u8; GRID]| {
                    tape.picture.iter().enumerate().all(|(y, row)| {
                        let mut cells = row.iter().zip(rows.iter());
                        cells.all(|(&letter, &top)| {
                            letter == b'.' || usize::from(top - b'0') > y + 1
                        })
                    })
                };
                let mut top = cells.body(digits.one_of(cuts().filter(fits)), 0);
                cells.letters(tape.picture, |x| x, 0, 0);
                if mirrored {
                    cells.mirror();
                    top.reverse();
                }
                let look = if choices > 0 {
                    mark.insert(marks::choose(eyes, digits.next(choices))).look
                } else {
                    digits.look(eyes, |_| true)
                };
                let (a, b) = (2 + look[1], 9 - look[1]);
                if let Some(mark) = &mark {
                    let y = below_all(&top);
                    cells.face([a, b], y, look);
                    cells.mark(mark, y, own.len() as u8);
                } else {
                    let hair = top[a - 1..=a + 1].iter().chain(&top[b - 1..=b + 1]);
                    cells.face([a, b], hair.fold(0, |y, &row| y.max(row)) + 1, look);
                }
            }
            _ => {
                let cat = block.extra == Extra::CatMouth;
                let (top, least);
                if let Extra::Dyed(way) = block.extra {
                    let pattern = digits.next(DYED[way].1);
                    // A row higher, there is room for any eyes above a muffler.
                    top = cells.body(digits.one_of(cuts()), -i32::from(eyes > 5));
                    least = 0;
                    let (block, place, _) = self.place();
                    let dyes = DYED_PAIRS[(block.first_pair + place) as usize].1;
                    dye = Some(DYES[dyes[digits.next(dyes.len())]]);
                    cells.dye(way, pattern, &top);
                } else if head == 0 {
                    // Boom, UwU and a cat mouth need room below the hair, and so do eyes above a muffler.
                    let shape = match eyes {
                        2 => digits.haircut(3..9, b'7'),
                        3 => digits.haircut(1..11, b'7'),
                        4 | 5 => digits.one_of(cuts()),
                        6.. => digits.one_of(
                            haircuts(1..11, b'6').filter(|rows| rows[0] < b'7' && rows[11] < b'7'),
                        ),
                        _ if cat => digits.haircut(1..11, b'7'),
                        _ => digits.haircut(0..0, b'7'),
                    };
                    top = cells.body(shape, 0);
                    least = 0;
                } else {
                    let i = digits.next(EARED_HEADS.len());
                    let down = digits.next(if choices > 0 { 2 } else { 3 });
                    top = cells.body(EARED_HEADS[i], down as i32 - 1);
                    least = if i < FIRST_HIGH_HEAD { 0 } else { down + 4 };
                }
                let look = if choices > 0 {
                    mark.insert(marks::choose(eyes, digits.next(choices))).look
                } else {
                    digits.look(eyes, |[.., mouth]| {
                        head > 0 || eyes > 1 || cat == (mouth > 4)
                    })
                };
                let [a, b] = [2 + look[1], 9 - look[1]];
                // The first row below the hair where the eyes fit. No lock may hang right next to
                // them, but ears may, except next to smiling ones and UwU, which are wider.
                let hair = top[a - 1..=a].iter().chain(&top[b..=b + 1]);
                let mut y = hair.copied().fold(least, usize::max);
                if head != 1 || look[0] == 6 || look[0] == 8 {
                    y = y.max(top[a + 1]).max(top[b - 1]);
                }
                if let Some(mark) = &mark {
                    let y = below_all(&top);
                    cells.face([a, b], y, look);
                    cells.mark(mark, y, u8::from(dye.is_some()));
                } else {
                    cells.face([a, b], y + 1, look);
                }
            }
        }

        match pose {
            0 => {}
            // rolled onto one side or the other
            1 => {
                for (i, c) in cells.0.into_iter().enumerate() {
                    let (x, y) = (i % GRID, i / GRID);
                    if side == 1 {
                        cells.set(y, GRID - 1 - x, c);
                    } else {
                        cells.set(GRID - 1 - y, x, c);
                    }
                }
            }
            // upside down
            2 => cells.0.reverse(),
            _ => {
                if digits.next(2) == 1 {
                    cells.flat(10, 10, 1); // a hand
                }
                if digits.next(2) == 1 {
                    cells.mirror();
                }
            }
        }
        let pair = self.pair() as usize;
        let mut colours = [0; MAX_COLOURS];
        let (first, rest) = colours.split_at_mut(5);
        first.copy_from_slice(&COLOURS[pair]);
        let mut paint = |first: usize, tracks: &[usize]| {
            for (colour, &track) in rest[first..].iter_mut().zip(tracks) {
                let Track { colours, pairs } = &TRACKS[track];
                *colour = colours[pairs.get(pair).map_or(0, |&i| usize::from(i - b'0'))];
            }
        };
        paint(0, own);
        if let Some(mark) = mark {
            paint(own.len() + usize::from(dye.is_some()), mark.tracks);
        }
        if let Some(dye) = dye {
            rest[0] = dye;
        }
        (colours, cells.0)
    }
}

/// Where the eyes go with something on the face, which needs all of the face below the hair.
fn below_all(top: &[usize; GRID]) -> usize {
    let deepest = top[1..11].iter().fold(0, |y, &row| y.max(row + 1));
    deepest.max(top[0]).max(top[11])
}

/// If a cell is in a cow spot of one of the two pictures.
fn cow_spot(picture: usize, x: usize, y: usize) -> bool {
    (COW_SPOTS[picture][y] >> (GRID - 1 - x)) & 1 == 1
}

/// The haircuts with the face starting above a row in all of these columns.
fn haircuts(columns: Range<usize>, below: u8) -> impl Iterator<Item = &'static [u8; GRID]> + Clone {
    let high = move |rows: &&[u8; GRID]| rows[columns.clone()].iter().all(|&row| row < below);
    HAIRCUTS.iter().copied().filter(high)
}

/// What is left of a face number. Each choice takes the lowest digit off, in its own base.
struct Digits(usize);

impl Digits {
    fn next(&mut self, count: usize) -> usize {
        let digit = self.0 % count;
        self.0 /= count;
        digit
    }

    fn pick<T: Copy>(&mut self, list: &[T]) -> T {
        list[self.next(list.len())]
    }

    fn one_of<T>(&mut self, list: impl Iterator<Item = T> + Clone) -> T {
        let digit = self.next(list.clone().count());
        { list }.nth(digit).expect("the digit is below the count")
    }

    fn haircut(&mut self, columns: Range<usize>, below: u8) -> &'static [u8; GRID] {
        self.one_of(haircuts(columns, below))
    }

    /// One of the looks that fit, for a choice of eyes.
    fn look(&mut self, eyes: usize, fits: impl Fn(Look) -> bool + Copy) -> Look {
        let all = LOOKS[eyes].iter().map(|look| look.map(usize::from));
        self.one_of(all.filter(|&look| fits(look)))
    }
}

/// A picture of 12 by 12 pixels as RGBA bytes, `size` pixels wide and high.
pub(crate) fn enlarge(pixels: &[[u8; 4]; 144], size: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(size as usize * size as usize * 4);
    for y in 0..size {
        let row = cell_at(y, size) * GRID;
        for x in 0..size {
            out.extend_from_slice(&pixels[row + cell_at(x, size)]);
        }
    }
    out
}

struct Cells([u8; 144]);

impl Cells {
    /// Colours one cell. Below the last row this does nothing.
    fn set(&mut self, x: usize, y: usize, c: u8) {
        if let Some(cell) = self.0.get_mut(y * GRID + x) {
            *cell = c;
        }
    }

    fn tall(&mut self, x: usize, y: usize) {
        self.set(x, y, 2);
        self.set(x, y + 1, 2);
    }

    /// Two cells side by side, starting at x.
    fn flat(&mut self, x: usize, y: usize, c: u8) {
        self.set(x, y, c);
        self.set(x + 1, y, c);
    }

    /// Fills each column with face, from the row in the shape and some more down. Returns those rows.
    fn body<const N: usize>(&mut self, shape: &[u8; N], down: i32) -> [usize; N] {
        let top = shape.map(|digit| (i32::from(digit - b'0') + down) as usize);
        for (x, top) in top.into_iter().enumerate() {
            (top..GRID).for_each(|y| self.set(x, y, 1));
        }
        top
    }

    /// Dyes hair in one of the patterns of a way in [`DYED`], above the row where the face starts in
    /// each column.
    fn dye(&mut self, way: usize, pattern: usize, top: &[usize; GRID]) {
        for (x, &end) in top.iter().enumerate() {
            for y in 0..end {
                let dyed = match way {
                    0 if pattern < GRID => x == pattern,
                    0 => {
                        // two columns wide: straight, or slanted to one side or the other
                        let left = (pattern - GRID) % 11;
                        match (pattern - GRID) / 11 {
                            0 => x == left || x == left + 1,
                            1 => x == left + y / 2 || x == left + y / 2 + 1,
                            _ => x + y / 2 == left || x + y / 2 == left + 1,
                        }
                    }
                    1 => {
                        (pattern..pattern + 3).contains(&x) && (y > 1 || x == pattern + 1 && y > 0)
                    }
                    2 => (x > 5) == (pattern == 1),
                    3 => y + if end > 4 { 2 } else { 1 } >= end,
                    4 => {
                        let from_side = if pattern % 2 == 1 { GRID - 1 - x } else { x };
                        (from_side + y > 8) == (pattern < 2)
                    }
                    // roots with an uneven edge: the hair below them is dyed, or they are
                    5 => y > 1 + usize::from((x + pattern) % 4 == 0),
                    6 => y < 2 + usize::from((x + pattern) % 4 == 0),
                    7 => (4..8).contains(&x) == (pattern == 0),
                    8 => (x / 2 + y / 2) % 2 == pattern,
                    9 => cow_spot(pattern, x, y),
                    10 => !(2..10).contains(&x),
                    _ => {
                        let left = [1, 2, 6, 7][pattern];
                        let corner = usize::from(y == 0 || y == 3);
                        y < 4 && (left + corner..left + 4 - corner).contains(&x)
                    }
                };
                if dyed {
                    self.set(x, y, 5);
                }
            }
        }
    }

    fn mirror(&mut self) {
        self.0.chunks_exact_mut(GRID).for_each(<[u8]>::reverse);
    }

    fn put(&mut self, picture: &[u8; 144]) {
        for (cell, &c) in self.0.iter_mut().zip(picture) {
            if c != b'.' {
                *cell = c - b'a' + 5;
            }
        }
    }

    /// Puts a tear, a sticker or a muffler on a face with its eyes at row y. `first` is how many colours there
    /// are before its own, after the five of every Peek.
    fn mark(&mut self, chosen: &Chosen, y: usize, first: u8) {
        let Chosen { mark, look, .. } = chosen;
        let [eyes, gap, ..] = *look;
        let mut left = mark.column;
        if mark.follows > 0 {
            left += gap;
        }
        if mark.follows > 1 && (eyes == 1 || eyes == 2) {
            left += 1;
        }
        let below = y as i32 + if eyes == 0 || eyes == 2 { 1 } else { 2 };
        let top = (below + mark.row).min(mark.lowest).max(mark.highest) as usize;
        // A drop on the hair goes to the other side if there is dye where it would be.
        let dyed = (0..3 * GRID).any(|i| i % GRID > 6 && self.0[i] == 5);
        let sides: &[bool] = match chosen.side {
            0 => &[false, true],
            1 => &[false],
            _ if mark.lowest == 0 && dyed => &[false],
            _ => &[true],
        };
        for &right in sides {
            let column = |i| if right { GRID - 1 - left - i } else { left + i };
            self.letters(mark.picture, column, top, first);
        }
    }

    /// Puts rows of letters at a row and some columns. `first` is how many colours there are before
    /// those of the letters, after the five of every Peek.
    fn letters(&mut self, rows: &[&[u8]], column: impl Fn(usize) -> usize, top: usize, first: u8) {
        for (j, row) in rows.iter().enumerate() {
            for (i, &letter) in row.iter().enumerate().filter(|(_, &letter)| letter != b'.') {
                self.set(column(i), top + j, letter - b'A' + 5 + first);
            }
        }
    }

    /// Eyes at columns a and b, and below them the cheeks and the mouth.
    fn face(&mut self, [a, b]: [usize; 2], y: usize, [eyes, _, cheeks, mouth]: Look) {
        match eyes {
            0 => {
                self.flat(a - 1, y, 2);
                self.flat(b, y, 2);
            }
            1 => [a, b].into_iter().for_each(|x| self.tall(x, y)),
            2 => {
                self.set(a, y, 2);
                self.set(b, y, 2);
            }
            4 => {
                self.tall(a, y);
                self.flat(b, y + 1, 2);
            }
            5 => {
                self.flat(a - 1, y + 1, 2);
                self.tall(b, y);
            }
            // smiling
            6 => {
                for x in [a, b] {
                    self.set(x, y, 2);
                    self.set(x - 1, y + 1, 2);
                    self.set(x + 1, y + 1, 2);
                }
            }
            // UwU
            8 => {
                for x in [a, b] {
                    self.set(x - 1, y, 2);
                    self.set(x + 1, y, 2);
                    self.flat(x - 1, y + 1, 2);
                    self.set(x + 1, y + 1, 2);
                }
            }
            // big, and Boom
            _ => {
                for x in [a - 1, a, b, b + 1] {
                    self.tall(x, y);
                }
                if eyes == 7 {
                    self.flat(5, y + 2, 2);
                    self.flat(4, y + 3, 2);
                    self.flat(6, y + 3, 2);
                    self.set(4, y + 4, 2);
                    self.set(7, y + 4, 2);
                }
            }
        }
        let y = y + if eyes == 0 || eyes == 2 { 1 } else { 2 };
        self.lower_face([a, b], y, cheeks, mouth, Over::Nothing);
    }

    /// Cheeks outside columns a and b, and a mouth in the middle. A smile below something
    /// over the eyes is flatter.
    fn lower_face(
        &mut self,
        [a, b]: [usize; 2],
        mut y: usize,
        cheeks: usize,
        mouth: usize,
        over: Over,
    ) {
        let cat = usize::from(mouth > 4);
        y += cat;
        if cheeks == 1 {
            self.set(a - 1 - cat, y, 3);
            self.set(b + 1 + cat, y, 3);
        }
        let x = (a + b - 1) / 2;
        if mouth == 5 {
            for x in [x - 1, x + 1, x + 3] {
                self.set(x, y, 2);
            }
            for x in [x, x + 2] {
                self.set(x, y + 1, 2);
            }
            return;
        }
        if mouth == 6 {
            for x in [x - 2, x, x + 1, x + 3] {
                self.set(x, y, 2);
            }
            for x in [x - 1, x + 2] {
                self.set(x, y + 1, 2);
            }
            self.flat(x, y + 1, 4);
            return;
        }
        if mouth == 2 {
            if over == Over::CrookedGlasses {
                self.set(x + 2, y - 1, 2);
            } else {
                self.set(x - 1, y, 2);
                self.set(x + 2, y, 2);
            }
            if over == Over::Nothing {
                y += 1;
            }
        }
        if mouth > 0 {
            self.flat(x, y, 2);
        }
        if mouth > 2 {
            // tongue out, or open
            self.flat(x, y + 1, if mouth == 3 { 4 } else { 2 });
        }
    }
}

/// The cell under a pixel. Samples at pixel centres, as an SVG renderer does, so faces stay
/// symmetrical.
pub(crate) fn cell_at(pixel: u32, size: u32) -> usize {
    ((2 * u64::from(pixel) + 1) * GRID as u64 / (2 * u64::from(size))) as usize
}
