// Turns the design into everything that depends on it. Run it after a change to drawing.mjs:
//
//   node design/settle.mjs
//
// It writes the tables of the spec and of all four packages, the test vectors, and the picture in the README. It gives
// every block its numbers. Blocks of a released set must stay as they are, and the tests check that.
import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import {
  ACCENTS, ACCESSORIES, BLACK, BLOCKS, COLOURS, COW_SPOTS, DEFAULT_SET, DYED, DYED_PAIRS, DYES, GOLD, HOOD_STANDS_OUT, KINDS, LOOKS, MARKS, PARTS, RANKS, SALT, SETS, SHAPES,
  TAPES, WHITE, accents, apart, dark, isDark, light, mix, rankOfStars, tapeColours,
} from './drawing.mjs';

const path = (p) => fileURLToPath(new URL('../' + p, import.meta.url));
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const indexIn = (list, item) => (list.includes(item) ? list.indexOf(item) : list.push(item) - 1);

// ---------- accessories ----------

// In a finished picture, cells that always change colour together share a letter. A track has the colour of that letter
// for every pair: the different colours, and which one each pair takes.
const tracks = [];
const trackOf = (list) => {
  const colours = [...new Set(list)];
  return indexIn(tracks, JSON.stringify([colours, colours.length > 1 ? list.map((c) => colours.indexOf(c)) : []]));
};
const accessories = ACCESSORIES.map(({ name, over = 0, variants, colours, picture, stepping, list }) => {
  const drawn = Array.from({ length: variants }, (_, variant) => COLOURS.map((pair) => colours(pair, variant)));
  const letters = [];
  const names = [];
  // Next to a hat of nearly the same colour, the hair is lighter in the five rows above the face.
  const lit = drawn.some((pairs) => pairs.some((c) => c['.']));
  const finish = (rows) =>
    rows.join('').padEnd(144, '.').replace(/./g, (letter, at) => {
      if (letter === '.' && !(lit && at < 60)) return '.';
      const cell = drawn.map((pairs) => pairs.map((c, pair) => c[letter] ?? COLOURS[pair][0]));
      const position = indexIn(letters, JSON.stringify(cell));
      names[position] ??= letter;
      return String.fromCharCode(97 + position);
    });
  if (list) finish(['H']); // a hood has the letter a
  const pictures = [finish(picture), stepping && finish(stepping)];
  return {
    name,
    over,
    /** What the rule for each letter of a hood picks from: the colours it has in every set. */
    choices: list && names.map((letter) => list.map((c) => c[letter])),
    picture: pictures[0],
    stepping: pictures[1],
    letters: letters.map((l) => JSON.parse(l)), // the colour of each letter, for every variant and every pair
    variants: drawn.map((_, variant) => letters.map((l) => trackOf(JSON.parse(l)[variant]))),
  };
});
// The letters A, B and C of a tear, a sticker or a muffler have the first colours after all others.
const marks = MARKS.map(({ colours, variants, picture, highest = 0, ...mark }) => {
  const letters = [...new Set(picture.join('').replaceAll('.', ''))].sort();
  const all = letters.map((letter) =>
    Array.from({ length: variants }, (_, variant) => COLOURS.map((pair) => colours(pair, variant)[letter])),
  );
  return { ...mark, highest, picture, letters: all, variants: Array.from({ length: variants }, (_, v) => all.map((l) => trackOf(l[v]))) };
});
// The four colours that tape can have, for every pair.
const tape = [0, 1, 2, 3].map((i) => COLOURS.map((pair) => tapeColours(pair)[i]));
if (tape.flat().includes(undefined)) throw new Error('Some hair has less than four tape colours');
const tapeTracks = tape.map(trackOf);
const lettersOf = ({ picture }) => new Set(picture.join('').replaceAll('.', '')).size;
const allTracks = tracks.map((t) => JSON.parse(t));
const maxColours = 8 + Math.max(...accessories.map((a) => a.variants[0].length));
if (maxColours > 16) throw new Error('A picture may have 16 colours at most, for PNG');
const thing = (name) => accessories.findIndex((a) => a.name === name);
const ninja = thing('ninja');

// ---------- blocks ----------

const STARS = ({ parts }) => Object.values(PARTS).reduce((sum, list, i) => sum + list[parts[i]].stars, 0);
// In place of an accessory: -3 is the first way to dye hair, -4 the next one, and so on. After those comes tape.
const [DYED_HAIR, CAT_MOUTH, NOTHING] = [-3, -2, -1];
const EXTRAS = { null: NOTHING, 'cat mouth': CAT_MOUTH };
const TAPED_HAIR = DYED_HAIR - DYED.length;
const dyed = (block) => DYED_HAIR - block.accessory;
if (DYED_PAIRS.some(({ pair }) => pair < 0)) throw new Error('Dyed hair in a colour pair that there is not');
/** The colour pair at a place in the range of a block. */
const pairAt = (isDyed, place) => (isDyed ? DYED_PAIRS[place].pair : place);
/** How many dyes each of the colour pairs of a block has. */
function dyesEach({ firstPair, pairs }) {
  const places = DYED_PAIRS.slice(firstPair, firstPair + pairs);
  const [count, ...others] = new Set(places.map(({ dyes }) => dyes.length));
  if (others.length || new Set(places.map(({ pair }) => pair)).size < pairs) throw new Error('Every pair once, with as many dyes');
  return count;
}
/** How many choices of a tear or a sticker there are: which one, on which side, with which look. */
const marksOf = (eyes, onHair) =>
  marks
    .filter((mark) => mark.eyes === eyes && (onHair || !mark.hair))
    .reduce((sum, { looks, variants, sides }) => sum + looks.length * variants.length * sides.length, 0);
marks.forEach((mark, i) => {
  if (mark.hair && marks[i + 1]?.eyes === mark.eyes && !marks[i + 1].hair) throw new Error('What is on the hair comes last');
});
/** How many faces a block has: the product of its digits, see SPEC.md. */
function facesOf({ parts: [pose, , head, eyes], accessory, stars, ...range }) {
  const stepping = pose === 3;
  const cuts = SHAPES.cutsFor(stars);
  const looks = (LOOKS[eyes] ?? []).filter(([, gap]) => gap > 0 || !stepping);
  const hasCat = ([, , , mouth]) => mouth > 4;
  const heads = (stepping ? SHAPES.steps : SHAPES.heads)[head]?.length;
  const { over, picture, variants: { length: variants } = [] } = accessories[accessory] ?? {};
  /** The look, or it and a tear, a sticker or a muffler. */
  const drawn = eyes > 3 ? marksOf(eyes, accessory < 0 && head % 2 === 0) : looks.length;
  const upright = () => {
    if (head === 3) return 2 * tape.length * cuts.filter(TAPES[TAPED_HAIR - accessory].fits).length * drawn;
    if (head === 2) return DYED[DYED_HAIR - accessory].patterns * cuts.length * dyesEach(range) * drawn;
    if (over > 3) {
      // No cheek of a cat mouth may be in the first or the last column, where the hood is or the ghost ends.
      const inside = looks.filter(([, gap, cheeks, mouth]) => gap || !cheeks || mouth < 5).length;
      // There is hair below everything on the edge of a hood, or a light tooth would run into the face.
      const fringes = SHAPES.fringes.filter((shape) => [...shape].every((row, x) => row > 5 || picture[4 * 12 + x] === 'a'));
      return (over > 4 ? 1 : fringes.length) * variants * inside;
    }
    if (over) return heads * variants * 9 * (over === 3 ? 2 : 1);
    if (accessory === ninja) return variants * looks.filter(([, , cheeks, mouth]) => !cheeks && mouth === 1).length;
    if (accessory >= 0) return cuts.length * variants * drawn;
    if (stepping) return heads * (eyes ? 2 : 3) * 3 * 2 * 2;
    if (head) return heads * (eyes > 3 ? 2 : 3) * drawn;
    if (eyes > 3) return (eyes > 5 ? SHAPES.mufflerHaircuts : cuts).length * drawn;
    if (accessory === CAT_MOUTH) return SHAPES.catHaircuts.length * looks.filter(hasCat).length;
    if (eyes < 2) return SHAPES.haircuts.length * looks.filter((look) => !hasCat(look)).length;
    return [SHAPES.boomHaircuts, SHAPES.catHaircuts][eyes - 2].length * looks.length;
  };
  return upright() * [1, 2, 1, 4][pose];
}
let peeks = 0;
const blocks = [];
const seen = new Set();
SETS.forEach((_, i) => {
  const mine = BLOCKS.filter(({ set }) => set === i + 1);
  for (const { extra, colours: [firstPair, pairs, named], ...rest } of mine) {
    const dye = DYED.findIndex(({ name }) => name === extra);
    const taped = TAPES.findIndex(({ name }) => name === extra);
    const accessory = EXTRAS[extra] ?? (taped >= 0 ? TAPED_HAIR - taped : dye < 0 ? thing(extra) : DYED_HAIR - dye);
    if (accessory === -1 && extra !== null) throw new Error(`There is no ${extra}`);
    const drawing = [rest.parts, extra, firstPair].join();
    if (seen.has(drawing)) throw new Error(`Twice: ${drawing}`);
    seen.add(drawing);
    const block = { ...rest, accessory, stars: STARS(rest), firstPair, pairs };
    const faces = facesOf(block);
    blocks.push({ ...block, start: peeks, faces, named });
    peeks += faces * pairs;
  }
});
if (peeks > 0x7fffffff) throw new Error('Peek numbers have to fit in a 32-bit column of a database');

// ---------- sets and ranks ----------

const gcd = (a, b) => (b ? gcd(b, a % b) : a);
const add = (list, key) => list.reduce((sum, item) => sum + item[key], 0);
const rankOf = (block) => rankOfStars(block.stars);

// How far nextFree goes over the pairs. One step has to change the hair, and so do two, three and four. Of the steps
// that manage that, take the one whose hair colours stay furthest apart, by a usual measure for the eye.
const channels = (c) => [0, 2, 4].map((i) => parseInt(c.slice(i, i + 2), 16));
function distance(a, b) {
  const [[r, g, b1], [r2, g2, b2]] = [channels(a), channels(b)];
  const mean = (r + r2) / 2;
  return Math.sqrt((2 + mean / 256) * (r - r2) ** 2 + 4 * (g - g2) ** 2 + (2 + (255 - mean) / 256) * (b1 - b2) ** 2);
}
function pairStepOf(isDyed, first, count) {
  const hair = (i) => COLOURS[pairAt(isDyed, first + (i % count))][0];
  const hairStep = (step, times) =>
    Array.from({ length: count }, (_, i) => distance(hair(i), hair(i + step * times)));
  const [{ step, least }] = Array.from({ length: count - 1 }, (_, i) => i + 1)
    .filter((step) => gcd(step, count) === 1)
    .map((step) => ({
      step,
      least: Math.min(...[1, 2, 3, 4].filter((times) => times < count).flatMap((times) => hairStep(step, times))),
      first: hairStep(step, 1).reduce((a, b) => a + b),
    }))
    .sort((a, b) => b.least - a.least || b.first - a.first || a.step - b.step);
  if (!least) throw new Error('No step over the colour pairs changes the hair every time');
  return step;
}

const rankOfKind = KINDS.map((name, kind) => {
  const [rank, ...others] = new Set(blocks.filter((b) => b.kind === kind).map(rankOf));
  if (rank === undefined || others.length) throw new Error(`All of the kind ${name} need the same rank`);
  return rank;
});

// A walk is a way over all Peeks of one set, kind and range of colours, in which every step changes the face and the hair.
const walks = [];
SETS.forEach((_, i) => KINDS.forEach((_, kind) => {
  const mine = blocks.filter((b) => b.set === i + 1 && b.kind === kind);
  const isDyed = ({ parts }) => parts[2] === 2;
  for (const range of new Set(mine.map((b) => [b.firstPair, b.named].join()))) {
    const [firstPair, pairs] = range.split(',').map(Number);
    const inRange = mine.filter((b) => [b.firstPair, b.named].join() === range);
    if (new Set(inRange.map(isDyed)).size > 1) throw new Error('A walk goes over places for dyed hair or over pairs, not both');
    const faces = add(inRange, 'faces');
    // Near the golden ratio, every few faces are far apart.
    let faceStep = Math.round(faces / ((1 + Math.sqrt(5)) / 2));
    while (gcd(faceStep, faces) !== 1) faceStep++;
    walks.push({ set: i + 1, kind, firstPair, pairs, pairStep: pairStepOf(isDyed(inRange[0]), firstPair, pairs), faces, faceStep });
  }
}));

const OF = 10_000;
const round = (n) => Math.round(n * 1e4) / 1e4;
const sets = SETS.map((chances, i) => {
  if (chances.reduce((a, b) => a + b) !== OF) throw new Error(`The chances of set ${i + 1} are ${chances.reduce((a, b) => a + b)} in all`);
  const mine = blocks.filter((b) => b.set <= i + 1);
  /** How many Peeks of a kind this set can give out. */
  const rooms = KINDS.map((_, kind) => mine.filter((b) => b.kind === kind).reduce((sum, b) => sum + b.faces * b.named, 0));
  if (chances.some((chance, kind) => chance && !rooms[kind])) throw new Error('A kind without a drawing');
  /** The chance of a block, out of 1,000. */
  const share = (b) => ((chances[b.kind] ?? 0) / OF) * 1000 * ((b.faces * b.named) / rooms[b.kind]);
  const parts = Object.entries(PARTS).map(([key, list], at) => [
    key, list.map((part, i) => ({ ...part, chance: round(mine.filter((b) => b.parts[at] === i).reduce((sum, b) => sum + share(b), 0)) })),
  ]);
  const ranks = RANKS.map((name, rank) => {
    const kinds = [...KINDS.keys()].filter((kind) => rankOfKind[kind] === rank);
    return { name, chance: kinds.reduce((sum, kind) => sum + (chances[kind] ?? 0), 0) / 10, room: kinds.reduce((sum, kind) => sum + rooms[kind], 0) };
  });
  // For two people, the chance that they get the same Peek.
  const clash = chances.reduce((sum, chance, kind) => sum + (chance && (chance / OF) ** 2 / rooms[kind]), 0);
  // How many ids that count up all get different Peeks.
  const ids = Math.min(...chances.map((chance, kind) => (chance ? Math.floor(rooms[kind] / chance) : Infinity))) * OF;
  const wearing = mine.filter((b) => b.accessory >= 0 || b.accessory <= DYED_HAIR || b.parts[3] > 3).reduce((sum, b) => sum + share(b), 0);
  return { chances, rooms, parts, ranks, clash, ids, wearing };
});
const { ranks, parts: partLists } = sets[DEFAULT_SET - 1];

// ---------- the tables of the spec ----------

const looks = LOOKS.map((list) => list.map((look) => look.join('')));
const rowsOf = (picture) => picture.match(/.{12}/g);
const spec = {
  salt: SALT,
  colours: COLOURS.map((row) => row.join(' ')),
  halves: SHAPES.halves,
  haircuts: SHAPES.haircuts,
  earedHeads: SHAPES.heads[1],
  firstHighHead: SHAPES.firstHighHead,
  steps: SHAPES.steps,
  cutHalves: SHAPES.cutHalves,
  cuts: SHAPES.cuts,
  fringeHalves: SHAPES.fringeHalves,
  fringes: SHAPES.fringes,
  looks,
  accessories: accessories.map(({ name, over, picture, stepping, variants }) => ({
    name, ...(over && { over }), picture: rowsOf(picture), ...(stepping && { stepping: rowsOf(stepping) }), variants,
  })),
  tracks: allTracks.map(([colours, pairs]) => ({ colours, pairs })),
  ninja,
  defaultSet: DEFAULT_SET,
  dyes: DYES,
  dyedPairs: DYED_PAIRS,
  dyed: DYED.map(({ name, patterns }) => ({ name, patterns })),
  cowSpots: COW_SPOTS,
  tapes: TAPES.map(({ name, picture }) => ({ name, picture })),
  tapeTracks,
  marks: marks.map(({ letters, looks, ...mark }) => ({ ...mark, looks: looks.map((look) => look.join('')) })),
  parts: Object.fromEntries(partLists),
  ranks,
  kinds: KINDS.map((name, kind) => ({ name, rank: rankOfKind[kind] })),
  sets: sets.map(({ chances }) => chances),
  blocks: blocks.map(({ accessory, ...b }) => ({
    ...b,
    ...(accessory === CAT_MOUTH && { catMouth: true }),
    ...(accessory <= DYED_HAIR && accessory > TAPED_HAIR && { dyed: dyed({ accessory }) }),
    ...(accessory <= TAPED_HAIR && { tape: TAPED_HAIR - accessory }),
    ...(accessory >= 0 && { accessory }),
  })),
  walks,
};
/** JSON with everything short on one line. */
function json(value, indent = '') {
  const line = JSON.stringify(value);
  if (typeof value !== 'object' || !value || line.length < 160 || value.every?.((v) => typeof v === 'number')) return line;
  const inside = indent + ' ';
  const items = Array.isArray(value)
    ? value.map((v) => inside + json(v, inside))
    : Object.entries(value).filter(([, v]) => v !== undefined).map(([k, v]) => `${inside}"${k}": ${json(v, inside)}`);
  const [open, close] = Array.isArray(value) ? '[]' : '{}';
  return `${open}\n${items.join(',\n')}\n${indent}${close}`;
}
writeFileSync(path('spec/tables.json'), json(spec) + '\n');

// ---------- the tables of the packages ----------

const lines = (list, per, indent) =>
  Array.from({ length: Math.ceil(list.length / per) }, (_, i) => indent + list.slice(i * per, i * per + per).join(', ') + ',\n').join('');
const quote = (s) => `'${s.replace(/['\\]/g, '\\$&')}'`;
const double = (s) => `"${s}"`;
const hex = (c) => '0x' + c;
/** For Rust and Blood, where a whole number is not a fraction. */
const float = (n) => (Number.isInteger(n) ? n + '.0' : String(n));
/** A small number as one character, counting from the character 0. */
const character = (n) => {
  if (n > 78) throw new Error('One character goes up to 78');
  return String.fromCharCode(48 + n);
};
const characters = (list) => list.map(character).join('');
const ABOUT = {
  salt: 'The starting number. It goes in front of every text before hashing.',
  halves: 'The row where the face starts, for each column of the left half. Any half goes with any mirrored one that ends within a row of it.',
  haircuts: 'The row where the face starts, for each column. These are for a Peek with only hair on its head.',
  tapes: 'Tape in the hair: its name, and its picture on the left side.',
  tapeTracks: 'The four colours that tape can have.',
  heads: 'The same for heads with ears or a tuft.',
  high: 'From this eared head on, the eyes stay below the ears.',
  steps: 'Stepping in from the left, for the first 10 columns, without ears or tufts and with them.',
  cutHalves: 'The same for hair under a hat, around tape, and with a dye.',
  cuts: 'Under a hat, around tape, and with a dye. Peeks with two or three stars have every fifth, and with more every 21st.',
  fringeHalves: 'The same for hair under the edge of a hood.',
  looks: 'Eyes, gap, cheeks and mouth, for each choice of eyes.',
  names: 'What a Peek can wear.',
  accessories: 'What a Peek can wear. A letter in the picture is a colour of its own, a dot shows what is below.',
  ninja: 'The one that covers all but the eyes.',
  dyes: 'The dyes for hair.',
  dyedPairs: 'The places for dyed hair: a colour pair, and positions in DYES. The ranges of blocks with dyed hair are places in this list.',
  cowSpots: 'Two pictures of cow spots: for each row, a bit for each column, with the highest for the left one.',
  dyed: 'How hair is dyed, and how many patterns there are for each haircut.',
  marks: 'Tears, stickers and mufflers.',
  sets: 'How many sets of designs there are.',
  usual: 'The set for a call that does not ask for one. It stays the same until a new major version.',
  count: 'How many different Peeks there are.',
  chances: 'For each set, how many of 10,000 texts, and of 10,000 ids that count up, get each kind.',
  blocks: 'A block is one drawing in a range of colour pairs. They are in the order of their numbers.',
  poses: 'Which way a Peek looks in.',
  wear: 'How special the thing is that a Peek wears.',
  headParts: 'The kinds of head.',
  eyes: 'The kinds of eyes, and what is around them.',
  ranks: 'The ranks, from the most common to the rarest.',
  walks: 'A walk goes over all Peeks of one set, kind and range of colours. Every step changes the face and the hair.',
};
const ABOUT_PARTS = { POSES: ABOUT.poses, WEAR: ABOUT.wear, HEADS: ABOUT.headParts, EYES: ABOUT.eyes };
const WALK = ['set', 'kind', 'firstPair', 'pairs', 'pairStep', 'faces', 'faceStep'];
const steps = SHAPES.steps;
const notFaces = (key) => key !== 'faces'; // the web package adds them up itself

// The web package is downloaded, so its tables are packed to come out small after gzip: what a short rule gives is not
// written out. The rules are in js/src, and this checks that each of them really gives what is in the design.

// Colour pairs: every hair with its faces. The faces with warm cheeks come first.
const warm = (face) => COLOURS.some((c) => c[1] === face && !isDark(c) && c[3] === 'ff6b8e');
const faces = [...new Set(COLOURS.map((c) => c[1]))].sort((a, b) => warm(b) - warm(a));
const hairs = [];
for (const c of COLOURS) {
  if (!same(c, (isDark(c) ? dark : light)(c))) throw new Error(`js/src/colours.ts does not make the colours of ${c}`);
  if (hairs.at(-1)?.hair !== c[0] || hairs.at(-1).faces.includes(faces.indexOf(c[1]))) hairs.push({ hair: c[0], isDark: isDark(c), faces: [] });
  hairs.at(-1).faces.push(faces.indexOf(c[1]));
}
if (faces.length > 32) throw new Error('js/src/colours.ts can read 32 faces'); // after that come small letters
/** For each pair, the first place that its hair has in that list. */
const hairOf = hairs.flatMap((h) => h.faces.map(() => hairs.findIndex((other) => other.hair === h.hair && other.isDark === h.isDark)));

/** A colour that js/src/colours.ts has a letter for, or the colour itself. */
const short = (colour) => ({ [WHITE]: 'W', [BLACK]: 'K', [GOLD]: 'G' })[colour] ?? colour;
/** How js/src/colours.ts gets the colour that one letter of a picture has in each pair. */
function ruleOf(colours, variant) {
  const is = (rule) => COLOURS.every((pair, i) => colours[i] === rule(pair, i));
  const [first] = colours;
  if (is(() => first)) return short(first);
  const bases = { H: ([hair]) => hair, F: ([, face]) => face, I: ([, , ink]) => ink, A: (pair) => accents(pair)[variant] };
  for (const [letter, base] of Object.entries(bases)) {
    if (is(base)) return letter;
    for (const to of [BLACK, WHITE]) {
      for (let t = 1; t < 100; t++) if (is((pair) => mix(base(pair), to, t))) return letter + short(to) + t;
    }
  }
  const onDark = colours[COLOURS.findIndex(isDark)];
  if (is((pair) => (isDark(pair) ? mix(first, WHITE, 72) : first))) return `${short(first)}~`;
  if (is((pair) => (isDark(pair) ? onDark : first))) return `${short(first)}~${short(onDark)}`;
  const some = (rule) => characters([...new Set(COLOURS.flatMap((pair, i) => (rule(pair, i) ? hairOf[i] : [])))]);
  if (is((pair, i) => (colours[i] === pair[0] ? pair[0] : mix(pair[0], WHITE, 45)))) {
    const lit = some(([hair], i) => colours[i] !== hair);
    if (is((pair, i) => (lit.includes(character(hairOf[i])) ? mix(pair[0], WHITE, 45) : pair[0]))) return `+${lit}`;
  }
  // The colour that most of them have goes first.
  const times = (colour) => colours.filter((c) => c === colour).length;
  const [usual, ...less] = [...new Set(colours)].sort((a, b) => times(b) - times(a));
  const others = less.map((colour) => [colour, some((_, i) => colours[i] === colour)]);
  const ofHair = (at) => others.find(([, list]) => list.includes(character(at)))?.[0] ?? usual;
  if (is((_, i) => ofHair(hairOf[i]) === colours[i] && colours[i])) return short(usual) + others.map((o) => `!${o.join('')}`).join('');
  const map = ACCENTS.map((accent) => colours[COLOURS.findIndex((pair) => accents(pair)[variant] === accent)] ?? WHITE);
  if (is((pair) => map[ACCENTS.indexOf(accents(pair)[variant])])) return `|${map.join('')}`;
  throw new Error('js/src/colours.ts has no rule that gives these colours. Add one there and here.');
}
/** The rules of every letter, with a slash between variants if they are not all the same. */
const rulesOf = ({ letters, choices }) =>
  letters.map((variants, i) => {
    if (new Set(choices?.[i]).size > 1) return hoodRuleOf(variants, choices[i], choices[0]);
    const rules = variants.map(ruleOf);
    return new Set(rules).size > 1 ? rules.join('/') : rules[0];
  }).join(' ');
/** The rule for a letter of a hood: its colour in every set of colours. */
function hoodRuleOf(variants, colours, hoods) {
  for (const [i, pair] of COLOURS.entries()) {
    const fit = colours.filter((_, at) => Math.min(apart(hoods[at], pair[0]), apart(hoods[at], pair[1])) >= HOOD_STANDS_OUT);
    if (variants.some((list, variant) => list[i] !== fit[(hairOf[i] + variant) % fit.length])) {
      throw new Error(`js/src/colours.ts does not make the colours of a hood for ${pair}`);
    }
  }
  return `=${colours.join('')}`;
}

/** Looks in a row that differ only in the mouth are written once, with all their mouths. */
const grouped = (all) => {
  const groups = [];
  for (const look of all) {
    const start = look.slice(0, 3).join('');
    if (groups.at(-1)?.startsWith(start)) groups[groups.length - 1] += look[3];
    else groups.push(look.join(''));
  }
  return groups.join(' ');
};
const lookGroups = LOOKS.map(grouped);

/** A picture as rows of digits. Lighter hair around a hat is drawn by js/src/draw.ts. */
function digitsOf({ letters, choices }, picture) {
  const lit = !choices && ruleOf(letters[0][0], 0)[0] === '+';
  if (lit && picture.includes('a', 60)) throw new Error('js/src/draw.ts makes only the five rows above the face lighter');
  const digits = picture.replace(/[a-z]/g, (letter) => (lit && letter === 'a' ? '.' : (letter.charCodeAt(0) - 97 + 5).toString(16)));
  return rowsOf(digits).map((row) => row.replace(/\.+$/, '')).join('/').replace(/\/+$/, '');
}

/** The poses have the same faces, but turned there are two sides, and stepping in two sides with a hand or without. */
const TIMES = [1, 2, 1, 4];

/** Blocks in a row that differ only in what they wear, and so in how many variants there are. */
const LOWEST = 24; // js/src/blocks.ts takes this off again
const groups = [];
const runs = [];
for (const b of blocks) {
  const run = [b.set, b.firstPair, b.pairs, b.named].join(', ');
  const each = b.faces / (accessories[b.accessory]?.variants.length ?? 1) / TIMES[b.parts[0]];
  if (!Number.isInteger(each)) throw new Error('js/src/blocks.ts does not give this number of faces');
  const key = [run, b.parts, b.kind, each].join();
  if (runs.at(-1)?.run !== run) runs.push({ run, count: 0 });
  if (groups.at(-1)?.key !== key) {
    groups.push({ key, parts: b.parts.join(''), kind: b.kind, each, things: '' });
    runs.at(-1).count++;
  }
  groups.at(-1).things += character(b.accessory + LOWEST);
}
/** Places for dyed hair in a row with the same hair and the same dyes: a character for the hair, one for each face, and digits. */
const placesOf = [];
for (const { pair, dyes } of DYED_PAIRS) {
  const hair = character(hairOf[pair]);
  const digits = dyes.map((dye) => dye.toString(16)).join('');
  const letter = String.fromCharCode(65 + faces.indexOf(COLOURS[pair][1]));
  if (isDark(COLOURS[pair]) || dyes.some((dye) => dye > 15)) throw new Error('js/src/colours.ts can not read these places');
  const last = placesOf.at(-1);
  if (last?.hair === hair && last.digits === digits) last.faces += letter;
  else placesOf.push({ hair, digits, faces: letter });
}
/** Cow spots as three digits for each row. */
const spots = COW_SPOTS.map((rows) => rows.map((row) => parseInt([...row.padEnd(12, '.')].map((c) => +(c === 'A')).join(''), 2)));
/** Tape in the hair, as the digits of js/src/packed.ts. */
const packedTape = ({ picture }) => picture.join('/').replace(/[A-D]/g, (letter) => letter.charCodeAt(0) - 60);
/** A tear, a sticker or a muffler in one line, see js/src/marks.ts. */
const packedMark = (mark) => {
  const places = [mark.eyes, mark.column, mark.follows, mark.row + 1, mark.lowest, mark.highest, +!!mark.hair];
  if (places.some((n) => n < 0 || n > 15)) throw new Error('js/src/marks.ts reads one digit for each of these');
  const picture = mark.picture.join('/').replace(/[A-C]/g, (letter) => letter.charCodeAt(0) - 60);
  const fields = [mark.name, places.map((n) => n.toString(16)).join('') + mark.sides, picture, grouped(mark.looks), rulesOf(mark)];
  if (fields.some((field) => field.includes('&'))) throw new Error('js/src/marks.ts splits these at every &');
  return fields.join('&');
};
const list = (items, per = 1) => `[\n${lines(items, per, '  ')}]`;
/** Strings of the same length as one string. */
const joined = (items, per = 6) =>
  Array.from({ length: Math.ceil(items.length / per) }, (_, i) => '  ' + quote(items.slice(i * per, i * per + per).join(''))).join(' +\n');
const js = (about, declaration) => `/** ${about} */\nexport const ${declaration};\n`;
writeFileSync(
  path('js/src/tables.ts'),
  [
    '// Written by design/settle.mjs. Do not change it by hand.\n',
    js(ABOUT.salt, `SALT = ${quote(SALT)}`),
    js('Every colour of a face, six digits each. The first ones go with warm cheeks.', `FACES =\n  ${quote(faces.join(''))}`),
    js('How many of those that are.', `WARM_FACES = ${faces.filter(warm).length}`),
    js('Every hair colour with its faces: one character each, counting from the character A. A dash is for dark faces.', `HAIRS =\n  ${quote(hairs.map((h) => h.hair + (h.isDark ? '-' : '') + String.fromCharCode(...h.faces.map((face) => 65 + face))).join(''))}`),
    js('The colours of small things, six digits each.', `ACCENTS = ${quote(ACCENTS.join(''))}`),
    js(ABOUT.halves, `HALVES =\n${joined(SHAPES.halves, 12)}`),
    js(ABOUT.heads, `EARED_HEADS =\n${joined(SHAPES.heads[1])}`),
    js(ABOUT.high, `FIRST_HIGH_HEAD = ${SHAPES.firstHighHead}`),
    js(ABOUT.steps, `STEP_SHAPES = ${list(steps.map((l) => quote(l.join(''))))}`),
    js(ABOUT.cutHalves, `CUT_HALVES = ${quote(SHAPES.cutHalves.join(''))}`),
    js(ABOUT.fringeHalves, `FRINGE_HALVES = ${quote(SHAPES.fringeHalves.join(''))}`),
    js(`${ABOUT.looks}\n * Ones that differ only in the mouth are together: the digits after the third are all mouths.`, `LOOKS = ${list(lookGroups.map(quote))}`),
    js(ABOUT.names, `ACCESSORY_NAMES = ${list(accessories.map((a) => quote(a.name)), 6)}`),
    js('One character for each of them: how many variants it has.', `VARIANTS =\n  ${quote(characters(accessories.map((a) => a.variants.length)))}`),
    js('One digit for each: if it goes over the eyes. 1 is glasses with a crooked smile below, 2 other glasses, 3 an eye patch, 4 a hood, 5 a ghost.', `OVER =\n  ${quote(characters(accessories.map((a) => a.over)))}`),
    js('Their pictures, with a space between them. The rows have a slash between them, and nothing that is empty at the end. A\n * digit is a colour, in base 16, and a dot shows what is below. After a line comes the picture for stepping in, if that is\n * another one.', `PICTURES =\n${accessories.map((a, i) => `  ${quote((i ? ' ' : '') + [a.picture, a.stepping].filter(Boolean).map((p) => digitsOf(a, p)).join('|'))}`).join(' +\n')}`),
    js('For each, the rules that give its colours, with a comma between them. See colours.ts.', `COLOUR_RULES =\n${accessories.map((a, i) => `  ${quote((i ? ',' : '') + rulesOf(a))}`).join(' +\n')}`),
    js(ABOUT.ninja, `NINJA = ${ninja}`),
    js(ABOUT.dyes, `DYES = ${quote(DYES.join(''))}`),
    js(`${ABOUT.dyedPairs}\n * Ones in a row with the same hair and dyes are together: a character for the hair, like in COLOUR_RULES, one for each face,\n * like in HAIRS, and one digit in base 16 for each dye.`, `DYED_PAIRS =\n  ${quote(placesOf.map((g) => g.hair + g.faces + g.digits).join(' '))}`),
    js(`${ABOUT.cowSpots} Three digits in base 16 for each row.`, `COW_SPOTS = ${list(spots.map((rows) => quote(rows.map((bits) => bits.toString(16).padStart(3, '0')).join(''))))}`),
    js(ABOUT.dyed, `DYED = [${DYED.map((d) => d.patterns).join(', ')}]`),
    js('What those are called, and then what the kinds of tape are called.', `DYED_NAMES = ${list([...DYED, ...TAPES].map((d) => quote(d.name)), 4)}`),
    js('Tape on the left side of the hair, like PICTURES.', `TAPES = ${quote(TAPES.map(packedTape).join(' '))}`),
    js(`${ABOUT.tapeTracks} A rule for each, like COLOUR_RULES.`, `TAPE_RULES =\n  ${quote(tape.map((colours) => ruleOf(colours, 0)).join('/'))}`),
    js(`${ABOUT.marks} In each are, with an & between them: the name;\n * one digit each in base 16 for the eyes part, the column, if it follows the eyes, one more than the row, the lowest\n * and the highest row and if it needs a head with only hair, and then the sides; the picture, like PICTURES; the looks, like LOOKS; and the rules for the colours, like COLOUR_RULES. SPEC.md says what these are.`, `MARKS = ${list(marks.map((m) => quote(packedMark(m))))}`),
    js(ABOUT.sets, `NEWEST_SET = ${SETS.length}`),
    js(ABOUT.usual, `DEFAULT_SET = ${DEFAULT_SET}`),
    js(ABOUT.count, `PEEK_COUNT = ${peeks}`),
    js(ABOUT.chances, `CHANCES = ${list(SETS.map((chances) => `[${chances.join(', ')}]`))}`),
    js(`${ABOUT.blocks}\n * Ones in a row that differ only in what they wear are a group. One digit per group for its pose, wear, head and eyes.`, `BLOCK_PARTS = ${list([0, 1, 2, 3].map((i) => quote(groups.map((g) => g.parts[i]).join(''))))}`),
    js('What the blocks of each group wear, one character each, counting from the character 0 for -24. So G is nothing, F a cat mouth,\n * E and the ones before it are in DYED, and the four before those are the kinds of tape.', `BLOCK_THINGS =\n  ${quote(groups.map((g) => g.things).join(' '))}`),
    js('Which kind each group is. All faces of a kind are equally likely. One character per group, counting from the character 0.', `BLOCK_KINDS =\n  ${quote(characters(groups.map((g) => g.kind)))}`),
    js('The number of faces of each block in a group, for each variant of what it wears, and before POSE_TIMES.', `BLOCK_FACES = ${list(groups.map((g) => g.each), 20)}`),
    js('How many times as many faces each pose has: turned to two sides, or from two sides with a hand or without.', `POSE_TIMES = [${TIMES.join(', ')}]`),
    js('How many groups in a row have this set, this first pair, this many pairs, and this many that can be given by name.', `BLOCK_RUNS = ${list(runs.map(({ run, count }) => `[${count}, ${run}]`))} as const`),
    js('The stars of each pose, wear, head and eyes.', `STARS = [${Object.values(PARTS).map((l) => `[${l.map((p) => p.stars).join(', ')}]`).join(', ')}]`),
    `/** One choice for a part of a Peek. */
export interface Part {
  /** For people to read. It may be renamed, so compare positions in the lists, not names. */
  readonly name: string;
  /** Chances out of 1,000 that a text gets it, in the default set. It is 0 for what only later sets have. */
  readonly chance: number;
  /** What it adds to the stars of a Peek. */
  readonly stars: number;
}`,
    ...partLists.map(([name, all]) => js(ABOUT_PARTS[name], `${name}: readonly Part[] = ${list(all.map((p) => `{ name: ${quote(p.name)}, chance: ${p.chance}, stars: ${p.stars} }`))}`)),
    `/** How rare a Peek is. */
export interface Rank {
  /** For people to read. It may be renamed, so compare positions in \`RANKS\`, not names. */
  readonly name: string;
  /** Chances out of 1,000 that a text gets this rank, in the default set. */
  readonly chance: number;
  /** How many Peeks of this rank the default set can give out: every face in every light colour pair. */
  readonly room: number;
}`,
    js(ABOUT.ranks, `RANKS: readonly Rank[] = ${list(ranks.map((r) => `{ name: ${quote(r.name)}, chance: ${r.chance}, room: ${r.room} }`))}`),
    js(`${ABOUT.walks}\n * The numbers are: ${WALK.filter(notFaces).join(', ')}.`, `WALKS = ${list(walks.map((w) => `[${WALK.filter(notFaces).map((key) => w[key]).join(', ')}]`))} as const`),
  ].join('\n'),
);

const rust = (about, declaration) => `/// ${about}\n${declaration};\n`;
const array = (items, per = 1) => `[\n${lines(items, per, '    ')}]`;
const shapesIn = (all, per = 6) => array(all.map((s) => `b"${s}"`), per);
const pairOfLists = (lists) => `[\n${lists.map((l) => `    &[\n${lines(l.map((s) => `b"${s}"`), 6, '        ')}    ],\n`).join('')}]`;
writeFileSync(
  path('rust/src/tables.rs'),
  [
    '// Written by design/settle.mjs. Do not change it by hand.\n',
    'use crate::{Accessory, Block, Extra, Mark, Over, Part, Rank, Tape, Track, Walk};\n',
    rust(ABOUT.salt, `pub(crate) const SALT: &str = "${SALT}"`),
    rust('Hair, face, ink, cheek and tongue of every pair.', `pub(crate) static COLOURS: [[u32; 5]; ${COLOURS.length}] = ${array(COLOURS.map((r) => `[${r.map(hex).join(', ')}]`))}`),
    rust(ABOUT.haircuts, `pub(crate) static HAIRCUTS: [&[u8; 12]; ${SHAPES.haircuts.length}] = ${shapesIn(SHAPES.haircuts)}`),
    rust(ABOUT.heads, `pub(crate) static EARED_HEADS: [&[u8; 12]; ${SHAPES.heads[1].length}] = ${shapesIn(SHAPES.heads[1])}`),
    rust(ABOUT.high, `pub(crate) const FIRST_HIGH_HEAD: usize = ${SHAPES.firstHighHead}`),
    rust(ABOUT.steps, `pub(crate) static STEP_SHAPES: [&[&[u8; 10]]; 2] = ${pairOfLists(steps)}`),
    rust(ABOUT.cuts, `pub(crate) static CUTS: [&[u8; 12]; ${SHAPES.cuts.length}] = ${shapesIn(SHAPES.cuts)}`),
    rust(ABOUT.fringeHalves, `pub(crate) static FRINGES: [&[u8; 12]; ${SHAPES.fringes.length}] = ${shapesIn(SHAPES.fringes)}`),
    rust(ABOUT.looks, `pub(crate) static LOOKS: [&[[u8; 4]]; ${looks.length}] = [\n${LOOKS.map((l) => `    &[\n${lines(l.map((k) => `[${k.join(', ')}]`), 8, '        ')}    ],\n`).join('')}]`),
    rust(ABOUT.accessories, `pub(crate) static ACCESSORIES: [Accessory; ${accessories.length}] = [\n${accessories.map((a) => {
      const picture = (p) => `b"\\\n${rowsOf(p).map((r) => `            ${r}`).join('\\\n')}"`;
      return `    Accessory {\n        name: "${a.name}",\n        over: Over::${['Nothing', 'CrookedGlasses', 'Glasses', 'EyePatch', 'Hood', 'Ghost'][a.over]},\n        picture: ${picture(a.picture)},\n        stepping: ${a.stepping ? `Some(${picture(a.stepping)})` : 'None'},\n        variants: &[${a.variants.map((v) => `&[${v.join(', ')}]`).join(', ')}],\n    },\n`;
    }).join('')}]`),
    rust(ABOUT.ninja, `pub(crate) const NINJA: usize = ${ninja}`),
    rust('The most colours one picture can have.', `pub(crate) const MAX_COLOURS: usize = ${maxColours}`),
    rust('The colours of accessories.', `pub(crate) static TRACKS: [Track; ${allTracks.length}] = [\n${allTracks.map(([colours, pairs]) => `    Track {\n        colours: &[${colours.map(hex).join(', ')}],\n        pairs: b"${characters(pairs).replaceAll('\\', '\\\\')}",\n    },\n`).join('')}]`),
    rust(ABOUT.dyes, `pub(crate) static DYES: [u32; ${DYES.length}] = [${DYES.map(hex).join(', ')}]`),
    rust(ABOUT.dyedPairs, `pub(crate) static DYED_PAIRS: [(u32, &[usize]); ${DYED_PAIRS.length}] = ${array(DYED_PAIRS.map(({ pair, dyes }) => `(${pair}, &[${dyes.join(', ')}])`), 4)}`),
    rust(ABOUT.cowSpots, `pub(crate) static COW_SPOTS: [[u16; ${spots[0].length}]; ${spots.length}] = [${spots.map((rows) => `[${rows.join(', ')}]`).join(', ')}]`),
    rust(ABOUT.dyed, `pub(crate) static DYED: [(&str, usize); ${DYED.length}] = [${DYED.map((d) => `("${d.name}", ${d.patterns})`).join(', ')}]`),
    rust(ABOUT.tapes, `pub(crate) static TAPES: [Tape; ${TAPES.length}] = [\n${TAPES.map((t) => `    Tape {\n        name: "${t.name}",\n        colours: ${lettersOf(t)},\n        picture: &[${t.picture.map((r) => `b"${r}"`).join(', ')}],\n    },\n`).join('')}]`),
    rust(`${ABOUT.tapeTracks} They are here twice, to start at any of them.`, `pub(crate) static TAPE_TRACKS: [usize; 8] = [${[...tapeTracks, ...tapeTracks].join(', ')}]`),
    rust(ABOUT.marks, `pub(crate) static MARKS: [Mark; ${marks.length}] = [\n${marks.map((m) => `    Mark {\n        name: "${m.name}",\n        eyes: ${m.eyes},\n        hair: ${!!m.hair},\n        column: ${m.column},\n        follows: ${m.follows},\n        row: ${m.row},\n        lowest: ${m.lowest},\n        highest: ${m.highest},\n        sides: &[${[...m.sides].join(', ')}],\n        picture: &[${m.picture.map((r) => `b"${r}"`).join(', ')}],\n        looks: &[\n${lines(m.looks.map((k) => `[${k.join(', ')}]`), 6, '            ')}        ],\n        variants: &[${m.variants.map((v) => `&[${v.join(', ')}]`).join(', ')}],\n    },\n`).join('')}]`),
    rust(ABOUT.sets, `pub(crate) const NEWEST_SET: u32 = ${SETS.length}`),
    rust(ABOUT.usual, `pub(crate) const DEFAULT_SET: u32 = ${DEFAULT_SET}`),
    rust(ABOUT.count, `pub(crate) const COUNT: u32 = ${peeks}`),
    rust(ABOUT.chances, `pub(crate) static CHANCES: [&[u32]; ${SETS.length}] = ${array(SETS.map((chances) => `&[${chances.join(', ')}]`))}`),
    rust(ABOUT.blocks, `pub(crate) static BLOCKS: [Block; ${blocks.length}] = ${array(blocks.map((b) => `Block { set: ${b.set}, kind: ${b.kind}, parts: [${b.parts.join(', ')}], extra: Extra::${{ [NOTHING]: 'Nothing', [CAT_MOUTH]: 'CatMouth' }[b.accessory] ?? (b.accessory <= TAPED_HAIR ? `Tape(${TAPED_HAIR - b.accessory})` : b.accessory < 0 ? `Dyed(${dyed(b)})` : `Accessory(${b.accessory})`)}, stars: ${b.stars}, start: ${b.start}, faces: ${b.faces}, first_pair: ${b.firstPair}, pairs: ${b.pairs}, named: ${b.named} }`))}`),
    ...partLists.map(([name, all]) => rust(ABOUT_PARTS[name], `pub static ${name}: [Part; ${all.length}] = ${array(all.map((p) => `Part { name: "${p.name}", chance: ${float(p.chance)}, stars: ${p.stars} }`))}`)),
    rust(ABOUT.ranks, `pub static RANKS: [Rank; ${ranks.length}] = ${array(ranks.map((r) => `Rank { name: "${r.name}", chance: ${float(r.chance)}, room: ${r.room} }`))}`),
    rust(ABOUT.walks, `pub(crate) static WALKS: [Walk; ${walks.length}] = ${array(walks.map((w) => `Walk { set: ${w.set}, kind: ${w.kind}, first_pair: ${w.firstPair}, pairs: ${w.pairs}, pair_step: ${w.pairStep}, faces: ${w.faces}, face_step: ${w.faceStep} }`))}`),
  ].join('\n'),
);

const tuple = (items) => `(${items.join(', ')}${items.length === 1 ? ',' : ''})`;
const tupled = (items, per = 1) => `(\n${lines(items, per, '    ')})`;
const python = (about, declaration) => `# ${about}\n${declaration}\n`;
writeFileSync(
  path('python/src/peeks/_tables.py'),
  [
    '# Written by design/settle.mjs. Do not change it by hand.\n# fmt: off\nfrom __future__ import annotations\n',
    python(ABOUT.salt, `SALT = ${double(SALT)}`),
    python('Hair, face, ink, cheek and tongue of every pair.', `COLOURS = ${tupled(COLOURS.map((r) => tuple(r.map(hex))))}`),
    python(ABOUT.halves, `HALVES = ${tupled(SHAPES.halves.map(double), 10)}`),
    python(ABOUT.heads, `EARED_HEADS = ${tupled(SHAPES.heads[1].map(double), 6)}`),
    python(ABOUT.high, `FIRST_HIGH_HEAD = ${SHAPES.firstHighHead}`),
    python(ABOUT.steps, `STEP_SHAPES = ${tupled(steps.map((l) => tuple(l.map(double))))}`),
    python(ABOUT.cutHalves, `CUT_HALVES = ${tupled(SHAPES.cutHalves.map(double), 10)}`),
    python(ABOUT.fringeHalves, `FRINGE_HALVES = ${tupled(SHAPES.fringeHalves.map(double), 10)}`),
    python(ABOUT.looks, `LOOKS = (\n${LOOKS.map((l) => `    (\n${lines(l.map(tuple), 8, '        ')}    ),\n`).join('')})`),
    python(
      `${ABOUT.accessories}\n# The name, what it goes over (1 the eyes, with a crooked smile below, 2 the eyes, 3 one eye, 4 for a hood, 5 for a ghost), the picture, the one for\n# stepping in, and for each variant the tracks of its letters.`,
      `ACCESSORIES: tuple[tuple[str, int, str, str, tuple[tuple[int, ...], ...]], ...] = (\n${accessories.map((a) => {
        const picture = (p) => `        (\n${rowsOf(p).map((r) => `            "${r}"`).join('\n')}\n        ),\n`;
        return `    (\n        "${a.name}",\n        ${a.over},\n${picture(a.picture)}${a.stepping ? picture(a.stepping) : '        "",\n'}        ${tuple(a.variants.map(tuple))},\n    ),\n`;
      }).join('')})`,
    ),
    python(ABOUT.ninja, `NINJA = ${ninja}`),
    python('The colours of accessories: one for everyone, or one per pair.', `TRACKS: tuple[tuple[int, ...], ...] = ${tupled(allTracks.map(([colours, pairs]) => tuple((pairs.length ? pairs.map((i) => colours[i]) : colours).map(hex))))}`),
    python(ABOUT.dyes, `DYES = ${tuple(DYES.map(hex))}`),
    python(ABOUT.dyedPairs, `DYED_PAIRS: tuple[tuple[int, tuple[int, ...]], ...] = ${tupled(DYED_PAIRS.map(({ pair, dyes }) => tuple([pair, tuple(dyes)])), 4)}`),
    python(ABOUT.cowSpots, `COW_SPOTS = ${tuple(spots.map(tuple))}`),
    python(ABOUT.dyed, `DYED = ${tuple(DYED.map((d) => tuple([double(d.name), d.patterns])))}`),
    python(ABOUT.tapes, `TAPES: tuple[tuple[str, tuple[str, ...]], ...] = ${tupled(TAPES.map((t) => tuple([double(t.name), tuple(t.picture.map(double))])))}`),
    python(ABOUT.tapeTracks, `TAPE_TRACKS = ${tuple(tapeTracks)}`),
    python(
      `${ABOUT.marks} The name, the eyes part, if it needs a head with only hair, the column, if it follows the eyes, the row, the lowest and\n# the highest row, the sides, the picture, the looks, and for each variant the tracks of its letters. SPEC.md says what these are.`,
      `MARKS: tuple[\n    tuple[str, int, bool, int, int, int, int, int, tuple[int, ...], tuple[str, ...], tuple[tuple[int, int, int, int], ...], tuple[tuple[int, ...], ...]],\n    ...,\n] = (\n${marks.map((m) => `    (\n        ${[double(m.name), m.eyes, m.hair ? 'True' : 'False', m.column, m.follows, m.row, m.lowest, m.highest, tuple([...m.sides])].join(', ')},\n        ${tuple(m.picture.map(double))},\n        (\n${lines(m.looks.map(tuple), 8, '            ')}        ),\n        ${tuple(m.variants.map(tuple))},\n    ),\n`).join('')})`,
    ),
    python(ABOUT.sets, `NEWEST_SET = ${SETS.length}`),
    python(ABOUT.usual, `DEFAULT_SET = ${DEFAULT_SET}`),
    python(ABOUT.count, `COUNT = ${peeks}`),
    python(ABOUT.chances, `CHANCES = ${tupled(SETS.map(tuple))}`),
    python(`${ABOUT.blocks}\n# Set, kind, pose, wear, head, eyes, accessory (-1 is nothing, -2 a cat mouth, -3 and below the ones in DYED, and then\n# the ones in TAPES), stars, first number, faces, first pair, pairs, and pairs that can be given by name.`, `BLOCKS = ${tupled(blocks.map((b) => tuple([b.set, b.kind, ...b.parts, b.accessory, b.stars, b.start, b.faces, b.firstPair, b.pairs, b.named])), 2)}`),
    ...partLists.map(([name, all]) => python(`${ABOUT_PARTS[name]} Name, chance and stars.`, `${name} = ${tupled(all.map((p) => tuple([double(p.name), p.chance, p.stars])))}`)),
    python(`${ABOUT.ranks} Name, chance and room.`, `RANKS = ${tupled(ranks.map((r) => tuple([double(r.name), r.chance, r.room])))}`),
    python(`${ABOUT.walks}\n# Set, kind, first pair, pairs, step over the pairs, faces, step over the faces.`, `WALKS = ${tupled(walks.map((w) => tuple(WALK.map((key) => w[key]))))}`),
  ].join('\n'),
);

const blood = (about, declaration) => `/// ${about}\npriv const ${declaration}\n`;
const shared = (about, declaration) => blood(about, declaration).replace('\npriv const', '\npub const');
// A constant in Blood cannot hold lists of different lengths. So those are all in one list, and whatever owns some of them
// knows where its own start.
const starts = (lists) => lists.map((_, i) => lists.slice(0, i).flat().length);
const lookLists = [...LOOKS, ...marks.map((m) => m.looks)];
const lookStarts = starts(lookLists);
const colourStarts = starts(allTracks.map(([colours]) => colours));
const variantLists = [...accessories, ...marks].map((a) => a.variants.flat());
const variantStarts = starts(variantLists);
const variantsOf = (a, i) => `variants: Variants { first: ${variantStarts[i]}, count: ${a.variants.length}, colours: ${a.variants[0].length} }`;
const rowsIn = (picture) => `[\n${lines(rowsOf(picture).map((r) => `b"${r}"`), 1, '            ')}        ]`;
const padded = (list, length, empty) => `[${[...list, ...Array(length - list.length).fill(empty)].join(', ')}]`;
const longest = (lists) => Math.max(...lists.map((l) => l.length));
const [tapeRows, markRows, mostDyes] = [TAPES.map((t) => t.picture), marks.map((m) => m.picture), DYED_PAIRS.map((p) => p.dyes)].map(longest);
if (new Set([...accessories, ...marks].flatMap((a, i) => a.variants.map((v) => `${i} ${v.length}`))).size !== variantLists.length) throw new Error('All variants of a thing need as many colours');
writeFileSync(
  path('blood/tables.blood'),
  [
    '/// The drawings, colours and chances. Written by design/settle.mjs. Do not change it by hand.\nnamespace peeks\n',
    blood(ABOUT.salt, `SALT: str = ${double(SALT)}`),
    blood('Hair, face, ink, cheek and tongue of every pair.', `COLOURS: [[u32; 5]; ${COLOURS.length}] = ${array(COLOURS.map((r) => `[${r.map(hex).join(', ')}]`))}`),
    blood(ABOUT.haircuts, `HAIRCUTS: [[u8; 12]; ${SHAPES.haircuts.length}] = ${shapesIn(SHAPES.haircuts)}`),
    blood(ABOUT.heads, `EARED_HEADS: [[u8; 12]; ${SHAPES.heads[1].length}] = ${shapesIn(SHAPES.heads[1])}`),
    blood(ABOUT.high, `FIRST_HIGH_HEAD: u64 = ${SHAPES.firstHighHead}`),
    blood('Stepping in from the left, for the first 10 columns, without ears or tufts.', `STEPS_PLAIN: [[u8; 10]; ${steps[0].length}] = ${shapesIn(steps[0])}`),
    blood('The same with ears or tufts.', `STEPS_EARED: [[u8; 10]; ${steps[1].length}] = ${shapesIn(steps[1])}`),
    blood(ABOUT.cuts, `CUTS: [[u8; 12]; ${SHAPES.cuts.length}] = ${shapesIn(SHAPES.cuts)}`),
    blood(ABOUT.fringeHalves, `FRINGES: [[u8; 12]; ${SHAPES.fringes.length}] = ${shapesIn(SHAPES.fringes)}`),
    blood('Eyes, gap, cheeks and mouth: first those for each choice of eyes, and then those of each mark.', `LOOKS: [[u8; 4]; ${lookLists.flat().length}] = ${array(lookLists.flat().map((k) => `[${[...k].join(', ')}]`), 8)}`),
    blood('Where the looks of each choice of eyes start, and how many there are.', `EYE_LOOKS: [(u64, u64); ${LOOKS.length}] = [${LOOKS.map((l, i) => `(${lookStarts[i]}, ${l.length})`).join(', ')}]`),
    blood(ABOUT.accessories, `ACCESSORIES: [Accessory; ${accessories.length}] = [\n${accessories.map((a, i) => `    Accessory {\n        name: "${a.name}",\n        over: .${['Nothing', 'CrookedGlasses', 'Glasses', 'EyePatch', 'Hood', 'Ghost'][a.over]},\n        picture: ${rowsIn(a.picture)},\n        stepping: ${a.stepping ? `.Some(${rowsIn(a.stepping)})` : '.None'},\n        ${variantsOf(a, i)},\n    },\n`).join('')}]`),
    blood(ABOUT.ninja, `NINJA: u64 = ${ninja}`),
    blood('The tracks of all variants, first those of the accessories and then those of the marks.', `VARIANT_TRACKS: [u64; ${variantLists.flat().length}] = ${array(variantLists.flat(), 20)}`),
    blood('The most colours one picture can have.', `MAX_COLOURS: u64 = ${maxColours}`),
    blood('For each track, where its colours start in TRACK_COLOURS, and which of them each pair takes.', `TRACKS: [Track; ${allTracks.length}] = ${array(allTracks.map(([, pairs], i) => `Track { first: ${colourStarts[i]}, pairs: "${characters(pairs).replaceAll('\\', '\\\\')}" }`))}`),
    blood('The colours of all tracks.', `TRACK_COLOURS: [u32; ${allTracks.flatMap(([colours]) => colours).length}] = ${array(allTracks.flatMap(([colours]) => colours).map(hex), 10)}`),
    blood(ABOUT.dyes, `DYES: [u32; ${DYES.length}] = [${DYES.map(hex).join(', ')}]`),
    blood(ABOUT.dyedPairs, `DYED_PAIRS: [DyedPair; ${DYED_PAIRS.length}] = ${array(DYED_PAIRS.map(({ pair, dyes }) => `DyedPair { pair: ${pair}, count: ${dyes.length}, dyes: ${padded(dyes, mostDyes, 0)} }`))}`),
    blood(ABOUT.cowSpots, `COW_SPOTS: [[u64; ${spots[0].length}]; ${spots.length}] = [${spots.map((rows) => `[${rows.join(', ')}]`).join(', ')}]`),
    blood(ABOUT.dyed, `DYED: [(str, u64); ${DYED.length}] = ${array(DYED.map((d) => `("${d.name}", ${d.patterns})`), 4)}`),
    blood(ABOUT.tapes, `TAPES: [Tape; ${TAPES.length}] = ${array(TAPES.map((t) => `Tape { name: "${t.name}", colours: ${lettersOf(t)}, picture: ${padded(t.picture.map(double), tapeRows, '""')} }`))}`),
    blood(`${ABOUT.tapeTracks} They are here twice, to start at any of them.`, `TAPE_TRACKS: [u64; 8] = [${[...tapeTracks, ...tapeTracks].join(', ')}]`),
    blood(`${ABOUT.marks} SPEC.md says what the numbers are.`, `MARKS: [Mark; ${marks.length}] = [\n${marks.map((m, i) => `    Mark {\n        name: "${m.name}",\n        eyes: ${m.eyes},\n        hair: ${!!m.hair},\n        column: ${m.column},\n        follows: ${m.follows},\n        row: ${m.row},\n        lowest: ${m.lowest},\n        highest: ${m.highest},\n        sides: b"${m.sides.padEnd(3, '.')}",\n        side_count: ${m.sides.length},\n        picture: ${padded(m.picture.map(double), markRows, '""')},\n        first_look: ${lookStarts[LOOKS.length + i]},\n        look_count: ${m.looks.length},\n        ${variantsOf(m, accessories.length + i)},\n    },\n`).join('')}]`),
    shared(`${ABOUT.sets} Every release of new designs adds one.`, `NEWEST_SET: u32 = ${SETS.length}`),
    shared(ABOUT.usual, `DEFAULT_SET: u32 = ${DEFAULT_SET}`),
    shared(`${ABOUT.count} Valid numbers are below it.`, `COUNT: u32 = ${peeks}`),
    blood(ABOUT.chances, `CHANCES: [[u32; ${KINDS.length}]; ${SETS.length}] = ${array(SETS.map((chances) => padded(chances, KINDS.length, 0)))}`),
    blood(ABOUT.blocks, `BLOCKS: [Block; ${blocks.length}] = ${array(blocks.map((b) => `Block { set: ${b.set}, kind: ${b.kind}, pose: ${b.parts[0]}, wear: ${b.parts[1]}, head: ${b.parts[2]}, eyes: ${b.parts[3]}, extra: ${{ [NOTHING]: '.Nothing', [CAT_MOUTH]: '.CatMouth' }[b.accessory] ?? (b.accessory <= TAPED_HAIR ? `.Tape(${TAPED_HAIR - b.accessory})` : b.accessory < 0 ? `.Dyed(${dyed(b)})` : `.Accessory(${b.accessory})`)}, stars: ${b.stars}, start: ${b.start}, faces: ${b.faces}, first_pair: ${b.firstPair}, pairs: ${b.pairs}, named: ${b.named} }`))}`),
    ...partLists.map(([name, all]) => shared(ABOUT_PARTS[name], `${name}: [Part; ${all.length}] = ${array(all.map((p) => `Part { name: "${p.name}", chance: ${float(p.chance)}, stars: ${p.stars} }`))}`)),
    shared(ABOUT.ranks, `RANKS: [Rank; ${ranks.length}] = ${array(ranks.map((r) => `Rank { name: "${r.name}", chance: ${float(r.chance)}, room: ${r.room} }`))}`),
    blood(ABOUT.walks, `WALKS: [Walk; ${walks.length}] = ${array(walks.map((w) => `Walk { set: ${w.set}, kind: ${w.kind}, first_pair: ${w.firstPair}, pairs: ${w.pairs}, pair_step: ${w.pairStep}, faces: ${w.faces}, face_step: ${w.faceStep} }`))}`),
  ].join('\n'),
);

// ---------- the vectors, and the picture in the README ----------

execFileSync('npm', ['run', 'vectors'], { cwd: path('js'), stdio: ['ignore', 'ignore', 'inherit'] });
const { peekNumber, peekSvg } = await import('../js/dist/index.js');
const wall = Array.from({ length: 80 }, (_, i) =>
  peekSvg(peekNumber(`wall ${i}`), { size: 12 })
    .replace('<svg xmlns="http://www.w3.org/2000/svg"', `<svg x="${(i % 16) * 12}" y="${Math.floor(i / 16) * 12}"`)
    .replace(' aria-hidden="true"', ''),
);
writeFileSync(
  path('assets/wall.svg'),
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 192 60" width="960" height="300" role="img"><title>A wall of Peeks</title>${wall.join('')}</svg>\n`,
);

// What the documents say.
const say = (n) => Math.round(n).toLocaleString('en');
console.log(`${say(peeks)} Peeks, ${say(add(blocks, 'faces'))} faces, ${COLOURS.length} pairs, ${blocks.length} blocks`);
sets.forEach(({ chances, rooms, ranks, clash, ids, wearing }, i) => {
  console.log(`Set ${i + 1}`);
  for (const r of ranks) console.log(`${r.name}: ${r.chance} in 1,000, room ${say(r.room)}`);
  chances.forEach((chance, kind) => console.log(`  ${chance / 10} in 1,000: ${KINDS[kind]}, room ${say(rooms[kind])}`));
  console.log(`${wearing.toFixed(1)} in 1,000 wear something.`);
  const same = (people) => (100 * -Math.expm1((-clash * people * (people - 1)) / 2)).toFixed(2);
  console.log(`Any two of 1,000 people match: ${same(1000)}%. An even chance at ${say(Math.sqrt((2 * Math.LN2) / clash))} people. Pairs that match among 10,000: ${(clash * 49_995_000).toFixed(2)}.`);
  console.log(`No shared Peek for the first ${say(ids)} ids that count up.`);
});
