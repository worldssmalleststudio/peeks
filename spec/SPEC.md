# How to draw Peeks

This is all you need to draw the same Peeks in another language. The tables are in [`tables.json`](tables.json), and names
`like this` below are keys in it. Check your work against [`vectors.json`](vectors.json).

Designs come in sets. A **block** is one drawing in a range of colour pairs, and it has a range of numbers of its own. A block
of a released set never moves and never looks different, and the chances of the set stay the same. New designs, and new
colours for old ones, are blocks of a new set, with numbers after all the others. So everybody keeps their face.

All arithmetic is on whole numbers. `/` rounds down and `%` is the remainder. Lists count from 0.

## 1. From text to a number

**Tidy the text.**

1. Remove white space from both ends: `09` to `0D`, `20`, `A0`, `1680`, `2000` to `200A`, `2028`, `2029`, `202F`, `205F`,
   `3000` and `FEFF`. This is what `trim` does in JavaScript. Many languages have a slightly different list: U+0085, for
   example, stays.
2. Turn it into lowercase with the full Unicode rules that do not depend on a language. `İ` becomes `i` and U+0307, and
   `Σ` at the end of a word becomes `ς`. Capitals from Unicode 16 or later stay on platforms that do not know them.
3. Put the `salt` in front, and take it all as UTF-8. Half of a surrogate pair becomes U+FFFD.

Nothing else changes. Spaces inside a text count, so `Mia Lee` and `MiaLee` are different texts. So are `ë` as one code
point and `e` followed by a combining mark. An app that gets names from both kinds of keyboard can normalise them first.

**Roll.** This is on unsigned 32-bit numbers that wrap around. Start with
`a = DEADBEEF`, `b = 41C6CE57`, `c = 9E3779B9`, `d = 85EBCA6B`, and for each byte `k` do these in order:

```
a = (a XOR k) * 9E3779B1      b = (b XOR k) * 5F356495      c = (c XOR k) * 38B34AE5      d = (d XOR k) * A1E38B93
a = a XOR (b >> 13)           b = b XOR (c >> 11)           c = c XOR (d >> 15)           d = d XOR (a >> 12)
```

The numbers after the multiplication signs are hexadecimal, the shifts are decimal. Then take 16 numbers from this
generator (sfc32) and throw them away:

```
t = a + b + d
a = b XOR (b >> 9)
b = c + (c << 3)
c = (c rotated left by 21) + t
d = d + 1
the number is t
```

From here on, `roll(m)` is the next number, `% m`.

**Choose the kind.** `sets` has a list of chances for each set, one for every kind in `kinds`. Without a wish for a set, take
`defaultSet`. Take `roll(10000)`, take each chance off it, and stop at the first that is more than what is left.

**Choose the Peek.** Take the `blocks` of this `kind`, from this set and the ones before it, in order. Each has `faces * named`
Peeks to give out, and all of them together are the `room`. With 64-bit numbers and the first roll first:

`i = (roll(2097152) * 4294967296 + roll(4294967296)) % room`

Go through these blocks, taking `faces * named` off `i`, and stop at the first that is more than what is left. The number is
`start + i`. So within a kind, every face in every light pair is equally likely.

## 2. From a number to its parts

There are 954,258,504 Peeks, numbered from 0. All faces of all blocks together, there are 3608874. A signed 32-bit number is
enough to store one.

A number belongs to the last block whose `start` is not above it. In that block, with `i = number - start`, the face is
`i % faces` and the pair is at position `i / faces`. The colours are those at `firstPair` and that position. There are `pairs`
of them, and the first `named` can be given by name. The others have a dark face, and can only be chosen. Hoods
and the ghost have only the light ones. For a block with `dyed`, `firstPair` and `pairs` are not about `colours` but about
`dyedPairs`: the entry there has the `pair`, and the `dyes` it can have.

To change somebody's colours, keep the face and change the pair. The same drawing can have more colours in a block of a
later set: one with the same parts, the same `accessory`, `catMouth`, `dyed` or `tape`, and the same number of `faces`. The last matters
for dyed hair: with one bright colour it is in blocks of its own, and stays among those.

A block has the four parts, its stars, and the `accessory` as a position in `accessories`, or `dyed` as a
position in the list `dyed`, or `tape` as one in the list `tapes`, if it has one. 0, 1 and 2 stars
are the first three `ranks`, 3 and 4 the next, 5 or more the last. The names of parts and ranks are only labels and may
change. All blocks of a kind have the same rank.

## 3. Drawing

The picture is 12 by 12 cells, x to the right and y down. Start with every cell as hair.

Let `n` be the face. Then take digits off `n`, lowest first: "a digit of 3" is `n % 3`,
then `n = n / 3`. A digit "from" a list is a position in it. Take them in this order:

1. With pose 1, the side: a digit of 2.
2. The digits of the head, from one of the sections below.
3. With pose 3, the hand and then the mirror: both a digit of 2.

A **shape** is a text with one digit per column: the row where the face starts. Drawing it fills the column with face from
there down.

`haircuts` are made from `halves`: every left half, in order, with every mirrored one, in order, that ends within a row of it in
the middle. `cuts` are made from `cutHalves` and `fringes` from `fringeHalves` in the same way. A block with two or three stars has only every fifth of the cuts,
at positions 0, 5, 10 and so on, and one with more stars only every 21st. Below, "a cut" is a digit from the ones that the block has.

### Face

It has two columns `a` and `b`, a row `y`, and a look from `looks`: four digits for eyes, gap, cheeks and mouth. "Two" means
a cell and the one to its right. "Tall" means a cell and the one below. All of these are ink.

| Eyes | |
| --- | --- |
| 0 | two at `(a-1, y)` and at `(b, y)` |
| 1 | tall at `(a, y)` and `(b, y)` |
| 2 | `(a, y)` and `(b, y)` |
| 3 | tall at columns `a-1`, `a`, `b` and `b+1` |
| 4 | tall at `(a, y)`, two at `(b, y+1)` |
| 5 | two at `(a-1, y+1)`, tall at `(b, y)` |
| 6 | for both columns `x`: `(x, y)`, `(x-1, y+1)` and `(x+1, y+1)` |
| 7 | as 3, then two at `(5, y+2)`, `(4, y+3)` and `(6, y+3)`, and `(4, y+4)` and `(7, y+4)` |
| 8 | for both columns `x`: `(x-1, y)` and `(x+1, y)`, then `(x-1, y+1)`, `(x, y+1)` and `(x+1, y+1)` |

Cheeks and mouth start at row `m`: `y+1` for eyes 0 and 2, `y+2` for the others.

- Cheeks 1: `(a-1, m)` and `(b+1, m)`.
- The mouth is at column `c = (a+b-1)/2`. 0 is none, and 1 is two at `(c, m)`.
- Mouth 2 is `(c-1, m)`, `(c+2, m)` and two at `(c, m+1)`. With `over` 1, see below, it
  is `(c+2, m-1)` and two at `(c, m)`. With `over` 2 and 3 it is `(c-1, m)`, two at `(c, m)`, and `(c+2, m)`.
- Mouth 3 is as 1, and two in the tongue colour at `(c, m+1)`. Mouth 4 is the same in ink.
- Mouths 5 and 6 are those of a cat. For these, `m` is one more, and the cheeks are one column further out: `(a-2, m)` and
  `(b+2, m)`. Mouth 5 is `(c-1, m)`, `(c+1, m)` and `(c+3, m)`, then `(c, m+1)` and `(c+2, m+1)`. Mouth 6 is `(c-2, m)`, two at
  `(c, m)`, `(c+3, m)`, then `(c-1, m+1)` and `(c+2, m+1)`, and two in the tongue colour at `(c, m+1)`.

Leave out cells below the last row.

A look is a digit from the list in `looks` for the eyes part. The columns are `a = 2 + gap` and `b = 9 - gap`.

### Head: nothing to wear, pose 0 to 2

- With head 0: a shape from `haircuts`, then a look.
  - With eyes 2, only haircuts with every digit below 7 in columns 3 to 8 count.
  - With eyes 3 or `catMouth`, only those with every digit below 7 in columns 1 to 10 count.
  - With eyes 0 and 1, only looks with mouth 5 or 6 count if the block has `catMouth`, and only the others if not.
- With head 1: a shape from `earedHeads`, a digit `d` of 3, then a look. Add `d - 1` to every row of the shape.

`y` is one more than the largest row of the shape at columns `a-1`, `a`, `a+1`, `b-1`, `b` and `b+1`. With head 1, leave out
`a+1` and `b-1`, unless the eyes are 6 or 8. For the eared heads from `firstHighHead` on, `y` is at least `d + 5`.

### Head: dyed hair

Digits, with `dyed` as the way:

1. A pattern from as many as `patterns` says for this way.
2. A cut.
3. A dye, from the `dyes` of the entry in `dyedPairs`. There are 4, or 1 for a bright colour.
4. A look, from the whole list for the eyes.

Draw the shape and the look as with head 0. A cell `(x, y)` of the hair, with `y` below the digit `e` of its column, is dyed if:

| Way | Pattern `p` | |
| --- | --- | --- |
| 0, stripe | 0 to 11 | `x = p` |
| | 12 to 22 | `x` is `p-12` or one more |
| | 23 to 33 | `x` is `p-23 + y/2` or one more |
| | 34 to 44 | `x` is `p-34 - y/2` or one more |
| 1, patch | 0 to 9 | `x` is `p`, `p+1` or `p+2`, and `y` is above 1, or above 0 for `p+1` |
| 2, half | 0 and 1 | `x` is below 6 for 0, and above 5 for 1 |
| 3, tips | 0 | `y` is `e-1`, or also `e-2` if `e` is above 4 |
| 4, slanted | 0 to 3 | `x + y` is above 8, with `11-x` for `x` if `p` is odd. For 2 and 3, the cells where it is not |
| 5, grown-out roots | 0 to 3 | `y` is 2 or more, or 3 or more if `x + p` is a multiple of 4 |
| 6, dyed roots | 0 to 3 | the cells that way 5 leaves out |
| 7, middle | 0 and 1 | `x` is 4 to 7 for 0, and any other for 1 |
| 8, checks | 0 and 1 | `x/2 + y/2`, both rounded down, is even for 0, and odd for 1 |
| 9, cow spots | 0 and 1 | there is an `A` at column `x` of row `y` of `cowSpots[p]` |
| 10, front locks | 0 | `x` is below 2 or above 9 |
| 11, round spot | 0 to 3 | in the 4 by 4 cells at row 0 and column 1, 2, 6 or 7, but not in a corner of them |

The colour is the one at the dye's position in the list `dyes`. Dyed hair only comes in the pairs of `dyedPairs`, so the two colours of the
hair always stand out from each other: with another hue, and a contrast of about 4 or more. A dye that can touch the face
has one of about 1.8 or more with that. The bright ones on their own were chosen by eye.

### Head: tape in the hair

Digits, with `tape` as the position in `tapes`:

1. The side, a digit of 2.
2. The first colour `c`, a digit of 4.
3. A cut. Only those with hair below all of the tape count: where the picture has a letter at column `x` and row `y`, the
   digit is above `y + 1`.
4. A look, from the whole list for the eyes.

Draw the shape, and the `picture` from the top left corner. A dot leaves the cell as it is. The letters from `A` have the
colours at positions `c`, `c+1`, `c+2` and `c+3` of `tapeTracks`, going on at 0 after 3. With side 1, flip the picture and the
shape left to right. Then draw the face as with head 0.

### Head: nothing to wear, pose 3

A shape from the list in `steps` for the head part, the eyes from `0 1 2`, or from `4 5` with eyes 1, the mouth from `1 3 4`,
cheeks of 2, and a digit `d` of 2. Add `d` to every row of the shape. Then draw the face with `a = 2`, `b = 7` and `y = 5 + d`.

### Head: an accessory

An accessory has a `picture`. Put it on top: a dot leaves the cell as it is, a letter is a colour of its own.

**Those with `over` 1 to 3** go over the eyes. Digits: a shape, one of the `variants`, then `k` of 9. With head 0 the shape is
from the `haircuts` with every digit below 7, and with head 1 from `earedHeads`. In the shape, every 7 becomes a 6. Draw it, then the picture. Then draw only cheeks `(k+1) / 5` and mouth
`(k+1) % 5`, with `a = 2`, `b = 9` and `m = 10`.

- With pose 3, the shape comes from the list in `steps` for the head part, the picture is `stepping`, and `b = 7` and `m = 9`.
- With `over` 3, an eye patch, there is one more digit of 2, and 1 flips the picture left to right.

**Those with `over` 4 and 5**, hoods and the ghost, cover all but the face. Digits: with `over` 4, a shape from `fringes`, then
one of the `variants`, and a look. Only shapes count that have hair below everything on the edge of the hood: where row 4 of
the picture has another letter than `a`, the digit is 6. Only looks count that have a gap above 0, no cheeks, or a mouth below
5. Draw the shape, or no hair at all with `over` 5, then the picture, and then the face with `y = 7`, or `y = 5` with `over` 5.

**All others.** Digits: a cut, one of the `variants`, and a look. Draw the shape, the picture, and the face with
`y = 7`.

- With pose 3, only looks with a gap above 0 count. Afterwards, move the picture two cells to the left. Columns 10 and 11
  become hair, and so does `(9, 5)`.
- The one at position `ninja` always has the first cut and takes no digit for it. Only looks with cheeks 0 and mouth 1
  count, and only the eyes are drawn, with `y = 6`.

### Tears, stickers and mufflers

With eyes 4 and above there is something on the face, from the list `marks`. Those with `eyes` equal to the eyes part count,
and ones with `hair` only with head 0 or 2 and no accessory. The digits are those of the head as above, with these changes:

- With nothing to wear, head 0 takes a cut for its shape. With head 1, `d` is a digit of 2.
- With eyes 6 and above, which are mufflers, head 0 takes its shape from the `haircuts` with every digit below 6 in columns 1 to
  10, and below 7 in columns 0 and 11. Dyed hair still takes a cut, but take 1 off every row of it.
- Then `y` is the largest of: one more than the largest row of the shape in columns 1 to 10, the row in column 0, and the row
  in column 11. With an accessory it is 7, as always.
- In place of the look there is one digit `t`, from as many as all marks that count have together. Each has as many as its
  `looks` times its `variants` times its `sides`. Go through them in order, taking that number off `t`, and stop at the first
  that is more than what is left. With `l` looks and `v` variants, the look is at position
  `t % l`, the variant at `(t / l) % v`, and the side at `t / l / v`.

Draw the head and the face as usual, then the `picture` on top. A dot leaves the cell as it is. The picture starts

- at column `column`, plus the gap of the look if `follows` is 1 or 2, plus 1 if `follows` is 2 and the eyes are 1 or 2,
- at row `m + row`, but at row `lowest` if that is less, and then at row `highest` if that is more. `m` is the row of the cheeks, see Face.

This is for the left, side 1. For side 2, column `x` becomes `11-x`, and side 0 draws both. One with `lowest` 0 goes to the left
instead if a dyed cell is in columns 7 to 11 of the first three rows. Leave out cells below the last row.

### Pose

- Pose 1: cell `(x, y)` moves to `(11-y, x)` for side 0, and to `(y, 11-x)` for side 1.
- Pose 2: cell `(x, y)` moves to `(11-x, 11-y)`.
- Pose 3: hand 1 is face at `(10, 10)` and `(11, 10)`. Then mirror 1 flips the picture left to right.

### Colours

The line of the pair in `colours` has hair, face, ink, cheek and tongue. The letters of an accessory, from `a`, take theirs
from the `tracks` that its variant lists. Such a track has `colours`, and in `pairs` which one each pair takes. If `pairs` is
empty, there is only one. The letters from `A` of a mark take theirs from the tracks of its variant in the same way.

## 4. Output

**Scaled pixels.** Pixel `p` of a picture `size` pixels wide shows cell `((2p + 1) * 12) / (2 * size)`, which is the cell
under the middle of the pixel.

**SVG.** One line, with no spaces between elements:

```
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12"[ width="S" height="S"] shape-rendering="crispEdges"
```

then ` role="img"><title>T</title>` with a title, or ` aria-hidden="true">` without one or with an empty one. Then
`<path fill="#rrggbb" d="..."/>` for hair, face, ink, cheek, tongue, the letters in order or the dye, and `A` and
`B` of a mark, then `</svg>`.

- Each path covers exactly the cells of its colour. One without cells is left out.
- Cells become rectangles written `Mx yhWvHh-Wz`. Go through the cells row by row. From each one that is not covered yet,
  go right as far as you can, then down while the whole width still fits.
- In the title, `&`, `<`, `>` and `"` become `&amp;`, `&lt;`, `&gt;` and `&quot;`. Characters that XML 1.0 does not allow
  become U+FFFD.

## 5. The next free one

This goes over the `walks`. Each has the blocks with its `set`, `kind` and `firstPair`, and with `named` equal to its `pairs`.
Its rank is the one of its kind.
Line up the faces of a walk: its blocks in order, each with all its faces. That makes `faces` of them.

Offer numbers in this order. For a dark pair, first the number itself. Then its own walk, the other walks of its rank, those
of each rank above it, and those of each rank below it, from near to far. Within a rank, keep the order of the list. Leave out
walks from later sets than the one you want, or than the block of the Peek itself if that is later.

Let `p` be the position of the pair in its block, and `x` the position of the face in its own walk. For a dark pair, add the
`pairStep` of its own walk to `p` and the `faceStep` to `x`. Every walk uses the same `p` and `x`. For every `k` from 0 up to
`faces * pairs`, with `q = k / pairs` and `r = k % pairs`, offer

- the pair at position `(p + r * pairStep) % pairs`
- with the face at position `(x + (faces - q + r) * faceStep) % faces`.

No step shares a factor with what it goes around, so each Peek of a walk comes up exactly once.

## 6. From an id that counts up to a number

This is for ids 0, 1, 2 and so on, and does not use the text.

**Shuffle.** `shuffle(x, size, key)` puts the numbers below `size` in another order, on unsigned 32-bit numbers that wrap
around. `mix(h)` is the end of MurmurHash3:

```
h = (h XOR (h >> 16)) * 85EBCA6B
h = (h XOR (h >> 13)) * C2B2AE35
h = h XOR (h >> 16)
```

Let `bits` be the number of bits in `size - 1`, and `low = bits / 2`. Split `x` into `b`, its lowest `low` bits, and `a`, the
bits above. Then do

```
a = a XOR (the lowest bits - low bits of mix(mix(key + 1) XOR b))
b = b XOR (the lowest low bits of mix(mix(key + 2) XOR a))
a = a XOR (the lowest bits - low bits of mix(mix(key + 3) XOR b))
b = b XOR (the lowest low bits of mix(mix(key + 4) XOR a))
```

and put `x` back together. While it is not below `size`, do the same again.

**The number.**

1. `block = id / 10000`, and `place = shuffle(id % 10000, 10000, block * 8)`.
2. Go through the chances of the set you want, taking each off `place`, and stop at the first that is more than what is left.
   That is the kind.
3. `count = block * chance + place`, with 64 bits.
4. `i = shuffle(count % room, room, 0 - 8 * (kind + 1))`, with the `room` of the kind, see section 1.
5. Go through the blocks of the kind as in section 1. The number is `start + i`.

## 7. Moving

The **edge** is where a Peek comes in from: the bottom for pose 0 and the top for pose 2. For pose 1 it is left for side 0 and
right for side 1. For pose 3 it is left, or right with mirror 1.

A **frame** has an offset: how many cells the Peek is behind its edge. For the bottom edge, cell `(x, y)` shows cell
`(x, y - offset)` of the picture, and the other edges are the same turned around. Where that is outside the picture, it is
hair for an offset above 0. For one below 0 it is the nearest cell inside.

The timing is in `vectors.json`, under `motion`. Offsets are always rounded to whole cells.

- **Slide in** from offset `f`, usually 12: takes `SLIDE_MS + f * SLIDE_MS_PER_PIXEL`. With `u` going from -1 to 0 and
  `s = SLIDE_OVERSHOOT`, the offset is `-f * ((s + 1) * u³ + s * u²)`.
- **Duck** from offset `f`: takes `DUCK_MS`. With `t` going from 0 to 1, the offset is `f + (12 - f) * t²`. A change of Peek
  ducks, and then slides in as the new one.
- **Hop**: offset -1 for the first half of `HOP_MS`, then 0.

`slides` and `hop` there have the milliseconds at which the offset changes, and what it changes to.
