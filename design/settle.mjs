// Turns the design into everything that depends on it. Run it after a change to drawing.mjs:
//
//   node design/settle.mjs
//
// It writes the tables of the spec and of all three packages, the test vectors, and the picture in the README. It gives
// every block its numbers. Blocks of a released set must stay as they are, and the tests check that.
import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import {
  ACCENTS, ACCESSORIES, BLACK, BLOCKS, COLOURS, DEFAULT_SET, DYED, DYES, DYE_OF, GOLD, LOOKS, MARKS, RANKS, SALT, SETS, SHAPES, TAPES, WHITE,
  accents, dark, fitting, isDark, light, mix, rankOfStars, tapeColours,
} from './drawing.mjs';

const path = (p) => fileURLToPath(new URL('../' + p, import.meta.url));
const indexIn = (list, item) => (list.includes(item) ? list.indexOf(item) : list.push(item) - 1);

// ---------- accessories ----------

// In a finished picture, cells that always change colour together share a letter. A track has the colour of that letter
// for every pair: the different colours, and which one each pair takes.
const tracks = [];
const trackOf = (list) => {
  const colours = [...new Set(list)];
  return indexIn(tracks, JSON.stringify([colours, colours.length > 1 ? list.map((c) => colours.indexOf(c)) : []]));
};
const accessories = ACCESSORIES.map(({ name, over = 0, variants, colours, picture, stepping }) => {
  const drawn = Array.from({ length: variants }, (_, variant) => COLOURS.map((pair) => colours(pair, variant)));
  const letters = [];
  // Next to a hat of nearly the same colour, the hair is lighter in the five rows above the face.
  const lit = drawn.some((pairs) => pairs.some((c) => c['.']));
  const finish = (rows) =>
    rows.join('').padEnd(144, '.').replace(/./g, (letter, at) => {
      if (letter === '.' && !(lit && at < 60)) return '.';
      const cell = drawn.map((pairs) => pairs.map((c, pair) => c[letter] ?? COLOURS[pair][0]));
      return String.fromCharCode(97 + indexIn(letters, JSON.stringify(cell)));
    });
  const pictures = [finish(picture), stepping && finish(stepping)];
  return {
    name,
    over,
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

const STARS = ({ set, parts }) => Object.values(SETS[set - 1]).reduce((sum, list, i) => sum + list[parts[i]].stars, 0);
// In place of an accessory: -5 is the first way to dye hair, -6 the next one, and so on. After those comes tape.
const [DYED_HAIR, MORE_HAIRCUTS_CAT, MORE_HAIRCUTS, CAT_MOUTH, NOTHING] = [-5, -4, -3, -2, -1];
const EXTRAS = { null: NOTHING, 'cat mouth': CAT_MOUTH, 'more haircuts': MORE_HAIRCUTS, 'more haircuts, cat mouth': MORE_HAIRCUTS_CAT };
const TAPED_HAIR = DYED_HAIR - DYED.length;
const dyed = (block) => DYED_HAIR - block.accessory;
const roomy = (from, to, all = SHAPES.haircuts) => all.filter((shape) => Math.max(...shape.slice(from, to)) < 7).length;
const canDye = (shape) => Math.max(...shape.slice(1, 11)) < 7 && Math.min(...shape) > 2;
const DYES_EACH = 4;
/** How many choices of a tear or a sticker there are: which one, on which side, with which look. */
const marksOf = (eyes, onHair) =>
  marks
    .filter((mark) => mark.eyes === eyes && (onHair || !mark.hair))
    .reduce((sum, { looks, variants, sides }) => sum + looks.length * variants.length * sides.length, 0);
marks.forEach((mark, i) => {
  if (mark.hair && marks[i + 1]?.eyes === mark.eyes && !marks[i + 1].hair) throw new Error('What is on the hair comes last');
});
/** How many faces a block has: the product of its digits, see SPEC.md. */
function facesOf({ parts: [pose, , head, eyes], accessory }) {
  const stepping = pose === 3;
  const looks = (LOOKS[eyes] ?? []).filter(([, gap]) => gap > 0 || !stepping);
  const hasCat = ([, , , mouth]) => mouth > 4;
  const heads = (stepping ? SHAPES.steps : SHAPES.heads)[head]?.length;
  const { over, variants: { length: variants } = [] } = accessories[accessory] ?? {};
  if (head === 3) return 2 * tape.length * TAPES[TAPED_HAIR - accessory].haircuts.length * (eyes > 3 ? marksOf(eyes, false) : looks.length);
  if (eyes > 3) {
    const drawn = marksOf(eyes, accessory < 0 && head !== 1);
    if (accessory >= 0) return SHAPES.cuts.length * variants * drawn;
    if (head === 2) return DYED[DYED_HAIR - accessory].patterns * SHAPES.cuts.length * DYES_EACH * drawn;
    return (head ? heads * 2 : (eyes > 5 ? SHAPES.mufflerHaircuts : SHAPES.haircuts.filter(canDye)).length) * drawn;
  }
  const upright = () => {
    if (head === 2) return DYED[DYED_HAIR - accessory].patterns * SHAPES.haircuts.filter(canDye).length * DYES_EACH * looks.length;
    if (accessory === CAT_MOUTH) return roomy(1, 11) * looks.filter(hasCat).length;
    if (accessory === MORE_HAIRCUTS_CAT) return roomy(1, 11, SHAPES.moreHaircuts) * looks.filter(hasCat).length;
    if (accessory === MORE_HAIRCUTS) return SHAPES.moreHaircuts.length * looks.filter((look) => !hasCat(look)).length;
    if (accessory === NOTHING) {
      if (stepping) return heads * (eyes ? 2 : 3) * 3 * 2 * 2;
      if (head) return heads * 3 * looks.length;
      if (eyes === 0) return SHAPES.haircuts.length * looks.filter((look) => !hasCat(look)).length;
      return [, SHAPES.haircuts.length, roomy(3, 9), roomy(1, 11)][eyes] * looks.length;
    }
    if (over) return heads * variants * 9 * (over === 3 ? 2 : 1);
    if (accessory === ninja) return variants * looks.filter(([, , cheeks, mouth]) => !cheeks && mouth === 1).length;
    return SHAPES.cuts.length * variants * looks.length;
  };
  return upright() * [1, 2, 1, 4][pose];
}
let peeks = 0;
const blocks = [];
SETS.forEach((_, i) => {
  const mine = BLOCKS.filter(({ set }) => set === i + 1);
  const together = mine.filter((b, at) => b.parts.join() !== mine[at - 1]?.parts.join()).map((b) => b.parts.join());
  if (new Set(together).size < together.length) throw new Error('Blocks with the same parts have to be next to each other');
  for (const { extra, colours: [firstPair, pairs, named], ...rest } of mine) {
    const dye = DYED.findIndex(({ name }) => name === extra);
    const taped = TAPES.findIndex(({ name }) => name === extra);
    const accessory = EXTRAS[extra] ?? (taped >= 0 ? TAPED_HAIR - taped : dye < 0 ? thing(extra) : DYED_HAIR - dye);
    if (accessory === -1 && extra !== null) throw new Error(`There is no ${extra}`);
    const block = { ...rest, accessory, stars: STARS(rest) };
    const faces = facesOf(block);
    if (dye >= 0) {
      for (let pair = firstPair; pair < firstPair + pairs; pair++) {
        const dyes = DYE_OF[pair] ?? '';
        if (dyes.length < DYES_EACH + dyes.startsWith('0')) throw new Error(`Pair ${pair} has too few dyes`);
      }
    }
    blocks.push({ ...block, start: peeks, faces, firstPair, pairs, named });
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
function pairStepOf(first, count) {
  const hairStep = (step, times) =>
    Array.from({ length: count }, (_, i) => distance(COLOURS[first + i][0], COLOURS[first + ((i + step * times) % count)][0]));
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

// A walk is a way over all Peeks of one set, rank and range of colours, in which every step changes the face and the hair.
const walks = [];
SETS.forEach((_, i) => RANKS.forEach((_, rank) => {
  const mine = blocks.filter((b) => b.set === i + 1 && rankOf(b) === rank);
  for (const range of new Set(mine.map((b) => [b.firstPair, b.named].join()))) {
    const [firstPair, pairs] = range.split(',').map(Number);
    const faces = add(mine.filter((b) => [b.firstPair, b.named].join() === range), 'faces');
    // Near the golden ratio, every few faces are far apart.
    let faceStep = Math.round(faces / ((1 + Math.sqrt(5)) / 2));
    while (gcd(faceStep, faces) !== 1) faceStep++;
    walks.push({ set: i + 1, rank, firstPair, pairs, pairStep: pairStepOf(firstPair, pairs), faces, faceStep });
  }
}));

const BLOCK_OF_IDS = 10_000;
const sets = SETS.map((chances, i) => {
  const mine = blocks.filter((b) => b.set <= i + 1);
  // The chance of every block, in millionths of a millionth, so the sums are nearly exact.
  const share = new Map(mine.map((b) => [b, 0]));
  chances.POSES.forEach((P, pose) => chances.WEAR.forEach((W, wear) => chances.HEADS.forEach((H, head) => chances.EYES.forEach((E, eyes) => {
    const parts = fitting(pose, wear, head, eyes).join();
    const fits = mine.filter((b) => b.parts.join() === parts);
    for (const b of fits) share.set(b, share.get(b) + (P.chance * W.chance * H.chance * E.chance * b.weight) / add(fits, 'weight'));
  }))));
  const ranks = RANKS.map((name, rank) => {
    const chance = Math.round(mine.filter((b) => rankOf(b) === rank).reduce((sum, b) => sum + share.get(b), 0)) / 1e9;
    const room = walks.filter((w) => w.set <= i + 1 && w.rank === rank).reduce((sum, w) => sum + w.faces * w.pairs, 0);
    return { name, chance, room, quota: Math.floor((chance * BLOCK_OF_IDS) / 1000) };
  });
  // How many of every 10,000 ids that count up get each rank. What is lost by rounding down goes to the largest rests.
  const rest = (r) => (r.chance * BLOCK_OF_IDS) / 1000 - Math.floor((r.chance * BLOCK_OF_IDS) / 1000);
  const missing = BLOCK_OF_IDS - add(ranks, 'quota');
  for (const r of [...ranks].sort((a, b) => rest(b) - rest(a)).slice(0, missing)) r.quota++;
  // For two people, the chance that they get the same Peek.
  const clash = [...share].reduce((sum, [b, s]) => sum + (s / 1e12) ** 2 / (b.faces * b.named), 0);
  return { chances, ranks, clash };
});
const { ranks } = sets[DEFAULT_SET - 1];
/** Every choice there is, with its chance in the default set. */
const usual = SETS[DEFAULT_SET - 1];
const partLists = Object.keys(usual).map((key) => [key, SETS.at(-1)[key].map((p, i) => ({ ...p, chance: usual[key][i]?.chance ?? 0 }))]);

// ---------- the tables of the spec ----------

const looks = LOOKS.map((list) => list.map((look) => look.join('')));
const rowsOf = (picture) => picture.match(/.{12}/g);
const spec = {
  salt: SALT,
  colours: COLOURS.map((row) => row.join(' ')),
  haircuts: SHAPES.haircuts,
  moreHaircuts: SHAPES.moreHaircuts,
  mufflerHaircuts: SHAPES.mufflerHaircuts,
  heads: SHAPES.heads,
  firstHighHead: SHAPES.firstHighHead,
  steps: SHAPES.steps,
  cuts: SHAPES.cuts,
  looks,
  accessories: accessories.map(({ name, over, picture, stepping, variants }) => ({
    name, ...(over && { over }), picture: rowsOf(picture), ...(stepping && { stepping: rowsOf(stepping) }), variants,
  })),
  tracks: allTracks.map(([colours, pairs]) => ({ colours, pairs })),
  ninja,
  defaultSet: DEFAULT_SET,
  dyes: DYES,
  dyeOf: DYE_OF,
  dyed: DYED.map(({ name, patterns }) => ({ name, patterns })),
  tapes: TAPES.map(({ name, picture, haircuts }) => ({ name, picture, haircuts })),
  tapeTracks,
  marks: marks.map(({ letters, looks, ...mark }) => ({ ...mark, looks: looks.map((look) => look.join('')) })),
  sets: sets.map(({ chances, ranks }) => ({ ...chances, ranks })),
  blocks: blocks.map(({ accessory, ...b }) => ({
    ...b,
    ...([MORE_HAIRCUTS, MORE_HAIRCUTS_CAT].includes(accessory) && { moreHaircuts: true }),
    ...([CAT_MOUTH, MORE_HAIRCUTS_CAT].includes(accessory) && { catMouth: true }),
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
/** A small number as one character, counting from the character 0. */
const character = (n) => {
  if (n > 78) throw new Error('One character goes up to 78');
  return String.fromCharCode(48 + n);
};
const characters = (list) => list.map(character).join('');
const ABOUT = {
  salt: 'The starting number. It goes in front of every text before hashing.',
  haircuts: 'The row where the face starts, for each column. These are for a Peek that wears nothing.',
  moreHaircuts: 'The same for the haircuts that came later. The eyes keep one more column away from these.',
  mufflerHaircuts: 'The ones of both that leave room for any eyes above a muffler.',
  tapes: 'Tape in the hair: its name, its picture on the left side, and the haircuts it goes with.',
  tapeTracks: 'The four colours that tape can have.',
  heads: 'The same for heads that can wear glasses, without ears or tufts and with them. The last also wear nothing.',
  high: 'From this eared head on, the eyes stay below the ears.',
  steps: 'Stepping in from the left, for the first 10 columns, without ears or tufts and with them.',
  cuts: 'Under an accessory.',
  looks: 'Eyes, gap, cheeks and mouth, for each choice of eyes.',
  names: 'What a Peek can wear.',
  accessories: 'What a Peek can wear. A letter in the picture is a colour of its own, a dot shows what is below.',
  ninja: 'The one that covers all but the eyes.',
  dyes: 'The dyes for hair.',
  dyeOf: 'The dyes of each colour pair, as positions in that list. There are four, and one more if the first is white.',
  dyed: 'How hair is dyed, and how many patterns there are for each haircut.',
  marks: 'Tears, stickers and mufflers.',
  sets: 'How many sets of designs there are.',
  usual: 'The set for a call that does not ask for one. It stays the same until a new major version.',
  count: 'How many different Peeks there are.',
  chances: 'For each set, the chances of every pose, wear, head and eyes, out of 1,000.',
  blocks: 'A block is one drawing in a range of colour pairs. They are in the order of their numbers.',
  poses: 'Which way a Peek looks in.',
  wear: 'How special the thing is that a Peek wears.',
  headParts: 'The kinds of head.',
  eyes: 'The kinds of eyes, and what is around them.',
  ranks: 'The ranks, from the most common to the rarest.',
  walks: 'A walk goes over all Peeks of one set, rank and range of colours. Every step changes the face and the hair.',
  quotas: 'For each set, how many of every 10,000 ids that count up get each rank.',
};
const ABOUT_PARTS = { POSES: ABOUT.poses, WEAR: ABOUT.wear, HEADS: ABOUT.headParts, EYES: ABOUT.eyes };
const chanceLists = SETS.map((set) => Object.values(set).map((list) => list.map((p) => p.chance)));
const quotas = sets.map((set) => set.ranks.map((r) => r.quota));
const WALK = ['set', 'rank', 'firstPair', 'pairs', 'pairStep', 'faces', 'faceStep'];
const steps = SHAPES.steps;
const notFaces = (key) => key !== 'faces'; // the web package adds them up itself

// The web package is downloaded, so its tables are packed to come out small after gzip: what a short rule gives is not
// written out. The rules are in js/src, and this checks that each of them really gives what is in the design.
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

// Colour pairs: every hair with its faces. The faces with warm cheeks come first.
const warm = (face) => COLOURS.some((c) => c[1] === face && !isDark(c) && c[3] === light(['000000', 'ffdac6'])[3]);
const faces = [...new Set(COLOURS.map((c) => c[1]))].sort((a, b) => warm(b) - warm(a));
const hairs = [];
for (const c of COLOURS) {
  if (!same(c, (isDark(c) ? dark : light)(c))) throw new Error(`js/src/colours.ts does not make the colours of ${c}`);
  if (hairs.at(-1)?.hair !== c[0]) hairs.push({ hair: c[0], isDark: isDark(c), faces: [] });
  hairs.at(-1).faces.push(faces.indexOf(c[1]));
}
if (faces.length > 32) throw new Error('js/src/colours.ts can read 32 faces'); // after that come small letters
const hairOf = hairs.flatMap((h, i) => h.faces.map(() => i));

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
const rulesOf = ({ letters }) =>
  letters.map((variants) => [...new Set(variants.map(ruleOf))].length > 1 ? variants.map(ruleOf).join('/') : ruleOf(variants[0], 0)).join(' ');

/** A haircut comes in up to three heights, and is written once, in the middle one. Plain heads are haircuts too. */
const moved = (shape, by) => shape.replace(/./g, (row) => Number(row) + by);
const haircuts = [];
for (const shape of SHAPES.haircuts) {
  if (![0, 1].some((by) => haircuts.length && moved(haircuts.at(-1), by) === shape)) haircuts.push(moved(shape, 1));
}
const atHeights = (all) =>
  [...new Set(all.flatMap((shape) => [-1, 0, 1].map((by) => moved(shape, by))))].filter((shape) => Math.max(...shape.slice(1, 11)) < 8);
const moreHaircuts = SHAPES.moreHaircutLines;
const bothWays = moreHaircuts.flatMap((shape) => [shape, [...shape].reverse().join('')]);
const [plainHeads, earedHeads] = SHAPES.heads;
if (!same(atHeights(haircuts), SHAPES.haircuts) || !same(atHeights(bothWays), SHAPES.moreHaircuts) || !same(haircuts.slice(0, plainHeads.length), plainHeads)) {
  throw new Error('js/src/draw.ts does not make these haircuts');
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

// Stars belong to a part, so that a block does not need its own.
const partStars = Object.values(SETS.at(-1)).map((list) => list.map((p) => p.stars));
for (const b of blocks) {
  if (b.stars !== b.parts.reduce((sum, part, i) => sum + partStars[i][part], 0)) throw new Error('A part has the same stars in every set');
}

/** A picture as rows of digits. Lighter hair around a hat is drawn by js/src/draw.ts. */
function digitsOf({ letters }, picture) {
  const lit = ruleOf(letters[0][0], 0)[0] === '+';
  if (lit && picture.includes('a', 60)) throw new Error('js/src/draw.ts makes only the five rows above the face lighter');
  const digits = picture.replace(/[a-z]/g, (letter) => (lit && letter === 'a' ? '.' : (letter.charCodeAt(0) - 97 + 5).toString(16)));
  return rowsOf(digits).map((row) => row.replace(/\.+$/, '')).join('/').replace(/\/+$/, '');
}

/** The poses have the same faces, but turned there are two sides, and stepping in two sides with a hand or without. */
const TIMES = [1, 2, 1, 4];

/** Blocks in a row that differ only in what they wear, and so in how many variants there are. */
const groups = [];
const runs = [];
for (const b of blocks) {
  const run = [b.set, b.firstPair, b.pairs, b.named].join(', ');
  const each = b.faces / (accessories[b.accessory]?.variants.length ?? 1) / TIMES[b.parts[0]];
  if (!Number.isInteger(each)) throw new Error('js/src/blocks.ts does not give this number of faces');
  const key = [run, b.parts, b.weight, each].join();
  if (runs.at(-1)?.run !== run) runs.push({ run, count: 0 });
  if (groups.at(-1)?.key !== key) {
    groups.push({ key, parts: b.parts.join(''), weight: b.weight, each, things: '' });
    runs.at(-1).count++;
  }
  groups.at(-1).things += character(b.accessory);
}
/** Tape in the hair, as the digits of js/src/packed.ts. */
const packedTape = ({ picture }) => picture.join('/').replace(/[A-D]/g, (letter) => letter.charCodeAt(0) - 60);
/** A tear, a sticker or a muffler in one line, see js/src/marks.ts. */
const packedMark = (mark) => {
  const places = [mark.eyes, mark.column, mark.follows, mark.row + 1, mark.lowest, mark.highest, +!!mark.hair];
  if (places.some((n) => n < 0 || n > 15)) throw new Error('js/src/marks.ts reads one digit for each of these');
  const picture = mark.picture.join('/').replace(/[A-C]/g, (letter) => letter.charCodeAt(0) - 60);
  const fields = [mark.name, places.map((n) => n.toString(16)).join('') + mark.sides, picture, grouped(mark.looks), rulesOf(mark)];
  if (fields.some((field) => field.includes('_'))) throw new Error('js/src/marks.ts splits these at every underscore');
  return fields.join('_');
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
    js(`${ABOUT.haircuts}\n * Each also comes one row higher and one row lower, if there is room and it is not here already.`, `HAIRCUT_SHAPES =\n${joined(haircuts)}`),
    js(`${ABOUT.moreHaircuts}\n * Each also comes mirrored, and then at those heights.`, `MORE_HAIRCUT_SHAPES =\n${joined(moreHaircuts)}`),
    js('How many of the first ones, from the start, are also for heads that can wear glasses.', `PLAIN_HEADS = ${plainHeads.length}`),
    js('The same for heads with ears or a tuft, with glasses or without.', `EARED_HEADS =\n${joined(earedHeads)}`),
    js(ABOUT.high, `FIRST_HIGH_HEAD = ${SHAPES.firstHighHead}`),
    js(ABOUT.steps, `STEP_SHAPES = ${list(steps.map((l) => quote(l.join(''))))}`),
    js(ABOUT.cuts, `CUTS =\n${joined(SHAPES.cuts)}`),
    js(`${ABOUT.looks}\n * Ones that differ only in the mouth are together: the digits after the third are all mouths.`, `LOOKS = ${list(lookGroups.map(quote))}`),
    js(ABOUT.names, `ACCESSORY_NAMES = ${list(accessories.map((a) => quote(a.name)), 6)}`),
    js('One character for each of them: how many variants it has.', `VARIANTS =\n  ${quote(characters(accessories.map((a) => a.variants.length)))}`),
    js('One digit for each: if it goes over the eyes. 1 is glasses with a crooked smile below, 2 other glasses, 3 an eye patch.', `OVER =\n  ${quote(characters(accessories.map((a) => a.over)))}`),
    js('Their pictures, with a space between them. The rows have a slash between them, and nothing that is empty at the end. A\n * digit is a colour, in base 16, and a dot shows what is below. After a line comes the picture for stepping in, if that is\n * another one.', `PICTURES =\n${accessories.map((a, i) => `  ${quote((i ? ' ' : '') + [a.picture, a.stepping].filter(Boolean).map((p) => digitsOf(a, p)).join('|'))}`).join(' +\n')}`),
    js('For each, the rules that give its colours, with a comma between them. See colours.ts.', `COLOUR_RULES =\n${accessories.map((a, i) => `  ${quote((i ? ',' : '') + rulesOf(a))}`).join(' +\n')}`),
    js(ABOUT.ninja, `NINJA = ${ninja}`),
    js(ABOUT.dyes, `DYES = ${quote(DYES.join(' '))}`),
    js(ABOUT.dyeOf, `DYE_OF =\n  ${quote(DYE_OF.join(' '))}`),
    js(ABOUT.dyed, `DYED = [${DYED.map((d) => d.patterns).join(', ')}]`),
    js('What those are called, and then what the kinds of tape are called.', `DYED_NAMES = ${list([...DYED, ...TAPES].map((d) => quote(d.name)), 4)}`),
    js('Tape on the left side of the hair, like PICTURES.', `TAPES = ${quote(TAPES.map(packedTape).join(' '))}`),
    js(`${ABOUT.tapeTracks} A rule for each, like COLOUR_RULES.`, `TAPE_RULES =\n  ${quote(tape.map((colours) => ruleOf(colours, 0)).join('/'))}`),
    js(`${ABOUT.marks} In each are, with an underscore between them: the name;\n * one digit each in base 16 for the eyes part, the column, if it follows the eyes, one more than the row, the lowest\n * and the highest row and if it needs a head with only hair, and then the sides; the picture, like PICTURES; the looks, like LOOKS; and the rules for the colours, like COLOUR_RULES. SPEC.md says what these are.`, `MARKS = ${list(marks.map((m) => quote(packedMark(m))))}`),
    js(ABOUT.sets, `NEWEST_SET = ${SETS.length}`),
    js(ABOUT.usual, `DEFAULT_SET = ${DEFAULT_SET}`),
    js(ABOUT.count, `PEEK_COUNT = ${peeks}`),
    js(ABOUT.chances, `CHANCES = ${list(chanceLists.map((l) => `[${l.map((c) => `[${c.join(', ')}]`).join(', ')}]`))}`),
    js(`${ABOUT.blocks}\n * Ones in a row that differ only in what they wear are a group. One digit per group for its pose, wear, head and eyes.`, `BLOCK_PARTS = ${list([0, 1, 2, 3].map((i) => quote(groups.map((g) => g.parts[i]).join(''))))}`),
    js('What the blocks of each group wear, one character each, counting from the character 0. A slash is nothing, a dot is a\n * cat mouth, a dash is one of the later haircuts, a comma is that with a cat mouth, and + * ) ( are the four in DYED.\n * The four after those are the kinds of tape.', `BLOCK_THINGS =\n  ${quote(groups.map((g) => g.things).join(' '))}`),
    js('When blocks have the same parts, one with twice the weight comes up twice as often. One digit per group.', `BLOCK_WEIGHTS =\n  ${quote(characters(groups.map((g) => g.weight)))}`),
    js('The number of faces of each block in a group, for each variant of what it wears, and before POSE_TIMES.', `BLOCK_FACES = ${list(groups.map((g) => g.each), 20)}`),
    js('How many times as many faces each pose has: turned to two sides, or from two sides with a hand or without.', `POSE_TIMES = [${TIMES.join(', ')}]`),
    js('How many groups in a row have this set, this first pair, this many pairs, and this many that can be given by name.', `BLOCK_RUNS = ${list(runs.map(({ run, count }) => `[${count}, ${run}]`))} as const`),
    js('The stars of each pose, wear, head and eyes.', `STARS = [${partStars.map((l) => `[${l.join(', ')}]`).join(', ')}]`),
    `/** One choice for a part of a Peek. */
export interface Part {
  /** For people to read. It may be renamed, so compare positions in the lists, not names. */
  readonly name: string;
  /** Chances out of 1,000 that a text rolls it. A few combinations do not exist, and then one part gives way.
   * This is in the default set. It is 0 for what only later sets have. */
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
    js(ABOUT.quotas, `QUOTAS = ${list(quotas.map((q) => `[${q.join(', ')}]`))}`),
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
    rust(ABOUT.moreHaircuts, `pub(crate) static MORE_HAIRCUTS: [&[u8; 12]; ${SHAPES.moreHaircuts.length}] = ${shapesIn(SHAPES.moreHaircuts)}`),
    rust(ABOUT.mufflerHaircuts, `pub(crate) static MUFFLER_HAIRCUTS: [&[u8; 12]; ${SHAPES.mufflerHaircuts.length}] = ${shapesIn(SHAPES.mufflerHaircuts)}`),
    rust(ABOUT.heads, `pub(crate) static HEAD_SHAPES: [&[&[u8; 12]]; 2] = ${pairOfLists(SHAPES.heads)}`),
    rust(ABOUT.high, `pub(crate) const FIRST_HIGH_HEAD: usize = ${SHAPES.firstHighHead}`),
    rust(ABOUT.steps, `pub(crate) static STEP_SHAPES: [&[&[u8; 10]]; 2] = ${pairOfLists(steps)}`),
    rust(ABOUT.cuts, `pub(crate) static CUTS: [&[u8; 12]; ${SHAPES.cuts.length}] = ${shapesIn(SHAPES.cuts)}`),
    rust(ABOUT.looks, `pub(crate) static LOOKS: [&[[u8; 4]]; ${looks.length}] = [\n${LOOKS.map((l) => `    &[\n${lines(l.map((k) => `[${k.join(', ')}]`), 8, '        ')}    ],\n`).join('')}]`),
    rust(ABOUT.accessories, `pub(crate) static ACCESSORIES: [Accessory; ${accessories.length}] = [\n${accessories.map((a) => {
      const picture = (p) => `b"\\\n${rowsOf(p).map((r) => `            ${r}`).join('\\\n')}"`;
      return `    Accessory {\n        name: "${a.name}",\n        over: Over::${['Nothing', 'CrookedGlasses', 'Glasses', 'EyePatch'][a.over]},\n        picture: ${picture(a.picture)},\n        stepping: ${a.stepping ? `Some(${picture(a.stepping)})` : 'None'},\n        variants: &[${a.variants.map((v) => `&[${v.join(', ')}]`).join(', ')}],\n    },\n`;
    }).join('')}]`),
    rust(ABOUT.ninja, `pub(crate) const NINJA: usize = ${ninja}`),
    rust('The most colours one picture can have.', `pub(crate) const MAX_COLOURS: usize = ${maxColours}`),
    rust('The colours of accessories.', `pub(crate) static TRACKS: [Track; ${allTracks.length}] = [\n${allTracks.map(([colours, pairs]) => `    Track {\n        colours: &[${colours.map(hex).join(', ')}],\n        pairs: b"${characters(pairs)}",\n    },\n`).join('')}]`),
    rust(ABOUT.dyes, `pub(crate) static DYES: [u32; ${DYES.length}] = [${DYES.map(hex).join(', ')}]`),
    rust(ABOUT.dyeOf, `pub(crate) static DYE_OF: [&[usize]; ${DYE_OF.length}] = ${array(DYE_OF.map((l) => `&[${[...l].join(', ')}]`), 6)}`),
    rust(ABOUT.dyed, `pub(crate) static DYED: [(&str, usize); ${DYED.length}] = [${DYED.map((d) => `("${d.name}", ${d.patterns})`).join(', ')}]`),
    rust(ABOUT.tapes, `pub(crate) static TAPES: [Tape; ${TAPES.length}] = [\n${TAPES.map((t) => `    Tape {\n        name: "${t.name}",\n        colours: ${lettersOf(t)},\n        picture: &[${t.picture.map((r) => `b"${r}"`).join(', ')}],\n        haircuts: &[\n${lines(t.haircuts.map((s) => `b"${s}"`), 6, '            ')}        ],\n    },\n`).join('')}]`),
    rust(`${ABOUT.tapeTracks} They are here twice, to start at any of them.`, `pub(crate) static TAPE_TRACKS: [usize; 8] = [${[...tapeTracks, ...tapeTracks].join(', ')}]`),
    rust(ABOUT.marks, `pub(crate) static MARKS: [Mark; ${marks.length}] = [\n${marks.map((m) => `    Mark {\n        name: "${m.name}",\n        eyes: ${m.eyes},\n        hair: ${!!m.hair},\n        column: ${m.column},\n        follows: ${m.follows},\n        row: ${m.row},\n        lowest: ${m.lowest},\n        highest: ${m.highest},\n        sides: &[${[...m.sides].join(', ')}],\n        picture: &[${m.picture.map((r) => `b"${r}"`).join(', ')}],\n        looks: &[\n${lines(m.looks.map((k) => `[${k.join(', ')}]`), 6, '            ')}        ],\n        variants: &[${m.variants.map((v) => `&[${v.join(', ')}]`).join(', ')}],\n    },\n`).join('')}]`),
    rust(ABOUT.sets, `pub(crate) const NEWEST_SET: u32 = ${SETS.length}`),
    rust(ABOUT.usual, `pub(crate) const DEFAULT_SET: u32 = ${DEFAULT_SET}`),
    rust(ABOUT.count, `pub(crate) const COUNT: u32 = ${peeks}`),
    rust(ABOUT.chances, `pub(crate) static CHANCES: [[&[u32]; 4]; ${SETS.length}] = ${array(chanceLists.map((l) => `[${l.map((c) => `&[${c.join(', ')}]`).join(', ')}]`))}`),
    rust(ABOUT.blocks, `pub(crate) static BLOCKS: [Block; ${blocks.length}] = ${array(blocks.map((b) => `Block { set: ${b.set}, parts: [${b.parts.join(', ')}], extra: Extra::${{ [NOTHING]: 'Nothing', [CAT_MOUTH]: 'CatMouth', [MORE_HAIRCUTS]: 'MoreHaircuts', [MORE_HAIRCUTS_CAT]: 'MoreHaircutsCat' }[b.accessory] ?? (b.accessory <= TAPED_HAIR ? `Tape(${TAPED_HAIR - b.accessory})` : b.accessory < 0 ? `Dyed(${dyed(b)})` : `Accessory(${b.accessory})`)}, weight: ${b.weight}, stars: ${b.stars}, start: ${b.start}, faces: ${b.faces}, first_pair: ${b.firstPair}, pairs: ${b.pairs}, named: ${b.named} }`))}`),
    ...partLists.map(([name, all]) => rust(ABOUT_PARTS[name], `pub static ${name}: [Part; ${all.length}] = ${array(all.map((p) => `Part { name: "${p.name}", chance: ${p.chance}, stars: ${p.stars} }`))}`)),
    rust(ABOUT.ranks, `pub static RANKS: [Rank; ${ranks.length}] = ${array(ranks.map((r) => `Rank { name: "${r.name}", chance: ${r.chance}, room: ${r.room} }`))}`),
    rust(ABOUT.walks, `pub(crate) static WALKS: [Walk; ${walks.length}] = ${array(walks.map((w) => `Walk { set: ${w.set}, rank: ${w.rank}, first_pair: ${w.firstPair}, pairs: ${w.pairs}, pair_step: ${w.pairStep}, faces: ${w.faces}, face_step: ${w.faceStep} }`))}`),
    rust(ABOUT.quotas, `pub(crate) static QUOTAS: [[u32; ${ranks.length}]; ${SETS.length}] = ${array(quotas.map((q) => `[${q.join(', ')}]`))}`),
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
    python(ABOUT.haircuts, `HAIRCUTS = ${tupled(SHAPES.haircuts.map(double), 6)}`),
    python(ABOUT.moreHaircuts, `MORE_HAIRCUTS = ${tupled(SHAPES.moreHaircuts.map(double), 6)}`),
    python(ABOUT.mufflerHaircuts, `MUFFLER_HAIRCUTS = ${tupled(SHAPES.mufflerHaircuts.map(double), 6)}`),
    python(ABOUT.heads, `HEAD_SHAPES = ${tupled(SHAPES.heads.map((l) => `(\n${lines(l.map(double), 6, '        ')}    )`))}`),
    python(ABOUT.high, `FIRST_HIGH_HEAD = ${SHAPES.firstHighHead}`),
    python(ABOUT.steps, `STEP_SHAPES = ${tupled(steps.map((l) => tuple(l.map(double))))}`),
    python(ABOUT.cuts, `CUTS = ${tupled(SHAPES.cuts.map(double), 6)}`),
    python(ABOUT.looks, `LOOKS = (\n${LOOKS.map((l) => `    (\n${lines(l.map(tuple), 8, '        ')}    ),\n`).join('')})`),
    python(
      `${ABOUT.accessories}\n# The name, what it goes over (1 the eyes, with a crooked smile below, 2 the eyes, 3 one eye), the picture, the one for\n# stepping in, and for each variant the tracks of its letters.`,
      `ACCESSORIES: tuple[tuple[str, int, str, str, tuple[tuple[int, ...], ...]], ...] = (\n${accessories.map((a) => {
        const picture = (p) => `        (\n${rowsOf(p).map((r) => `            "${r}"`).join('\n')}\n        ),\n`;
        return `    (\n        "${a.name}",\n        ${a.over},\n${picture(a.picture)}${a.stepping ? picture(a.stepping) : '        "",\n'}        ${tuple(a.variants.map(tuple))},\n    ),\n`;
      }).join('')})`,
    ),
    python(ABOUT.ninja, `NINJA = ${ninja}`),
    python('The colours of accessories: one for everyone, or one per pair.', `TRACKS: tuple[tuple[int, ...], ...] = ${tupled(allTracks.map(([colours, pairs]) => tuple((pairs.length ? pairs.map((i) => colours[i]) : colours).map(hex))))}`),
    python(ABOUT.dyes, `DYES = ${tuple(DYES.map(hex))}`),
    python(ABOUT.dyeOf, `DYE_OF = ${tupled(DYE_OF.map((l) => tuple([...l])), 6)}`),
    python(ABOUT.dyed, `DYED = ${tuple(DYED.map((d) => tuple([double(d.name), d.patterns])))}`),
    python(ABOUT.tapes, `TAPES: tuple[tuple[str, tuple[str, ...], tuple[str, ...]], ...] = (\n${TAPES.map((t) => `    (\n        "${t.name}",\n        ${tuple(t.picture.map(double))},\n        (\n${lines(t.haircuts.map(double), 6, '            ')}        ),\n    ),\n`).join('')})`),
    python(ABOUT.tapeTracks, `TAPE_TRACKS = ${tuple(tapeTracks)}`),
    python(
      `${ABOUT.marks} The name, the eyes part, if it needs a head with only hair, the column, if it follows the eyes, the row, the lowest and\n# the highest row, the sides, the picture, the looks, and for each variant the tracks of its letters. SPEC.md says what these are.`,
      `MARKS: tuple[\n    tuple[str, int, bool, int, int, int, int, int, tuple[int, ...], tuple[str, ...], tuple[tuple[int, int, int, int], ...], tuple[tuple[int, ...], ...]],\n    ...,\n] = (\n${marks.map((m) => `    (\n        ${[double(m.name), m.eyes, m.hair ? 'True' : 'False', m.column, m.follows, m.row, m.lowest, m.highest, tuple([...m.sides])].join(', ')},\n        ${tuple(m.picture.map(double))},\n        (\n${lines(m.looks.map(tuple), 8, '            ')}        ),\n        ${tuple(m.variants.map(tuple))},\n    ),\n`).join('')})`,
    ),
    python(ABOUT.sets, `NEWEST_SET = ${SETS.length}`),
    python(ABOUT.usual, `DEFAULT_SET = ${DEFAULT_SET}`),
    python(ABOUT.count, `COUNT = ${peeks}`),
    python(ABOUT.chances, `CHANCES = ${tupled(chanceLists.map((l) => tuple(l.map(tuple))))}`),
    python(`${ABOUT.blocks}\n# Set, pose, wear, head, eyes, accessory (-1 is nothing, -2 a cat mouth, -3 one of the later haircuts, -4 that with a\n# cat mouth, -5 and below the ones in DYED, and then\n# the ones in TAPES), weight, stars,\n# first number, faces, first pair, pairs, and pairs that can be given by name.`, `BLOCKS = ${tupled(blocks.map((b) => tuple([b.set, ...b.parts, b.accessory, b.weight, b.stars, b.start, b.faces, b.firstPair, b.pairs, b.named])), 2)}`),
    ...partLists.map(([name, all]) => python(`${ABOUT_PARTS[name]} Name, chance and stars.`, `${name} = ${tupled(all.map((p) => tuple([double(p.name), p.chance, p.stars])))}`)),
    python(`${ABOUT.ranks} Name, chance and room.`, `RANKS = ${tupled(ranks.map((r) => tuple([double(r.name), r.chance, r.room])))}`),
    python(`${ABOUT.walks}\n# Set, rank, first pair, pairs, step over the pairs, faces, step over the faces.`, `WALKS = ${tupled(walks.map((w) => tuple(WALK.map((key) => w[key]))))}`),
    python(ABOUT.quotas, `QUOTAS = ${tupled(quotas.map(tuple))}`),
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
sets.forEach(({ ranks, clash }, i) => {
  console.log(`Set ${i + 1}`);
  for (const r of ranks) console.log(`${r.name}: ${r.chance} in 1,000, room ${say(r.room)}, full at ${say(r.room / (r.chance / 1000))} people`);
  console.log(`An even chance of a shared Peek at ${say(Math.sqrt((2 * Math.LN2) / clash))} people.`);
  console.log(`No shared Peek for the first ${say(Math.min(...ranks.map((r) => Math.floor(r.room / r.quota))) * BLOCK_OF_IDS)} ids that count up.`);
});
