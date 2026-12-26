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
  ACCESSORIES, BLOCKS, COLOURS, DEFAULT_SET, DYED, DYES, DYE_OF, LOOKS, RANKS, SALT, SETS, SHAPES, fitting, rankOfStars,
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
    variants: drawn.map((_, variant) => letters.map((l) => trackOf(JSON.parse(l)[variant]))),
  };
});
const allTracks = tracks.map((t) => JSON.parse(t));
const maxColours = 5 + Math.max(...accessories.map((a) => a.variants[0].length));
if (maxColours > 16) throw new Error('A picture may have 16 colours at most, for PNG');
const thing = (name) => accessories.findIndex((a) => a.name === name);
const ninja = thing('ninja');

// ---------- blocks ----------

const STARS = ({ set, parts }) => Object.values(SETS[set - 1]).reduce((sum, list, i) => sum + list[parts[i]].stars, 0);
// In place of an accessory: -4 is the first way to dye hair, -5 the next one, and so on.
const [DYED_HAIR, CAT_MOUTH, NOTHING] = [-4, -2, -1];
const dyed = (block) => DYED_HAIR - block.accessory;
const roomy = (from, to) => SHAPES.haircuts.filter((shape) => Math.max(...shape.slice(from, to)) < 7).length;
const canDye = (shape) => Math.max(...shape.slice(1, 11)) < 7 && Math.min(...shape) > 2;
const DYES_EACH = 4;
/** How many faces a block has: the product of its digits, see SPEC.md. */
function facesOf({ parts: [pose, , head, eyes], accessory }) {
  const stepping = pose === 3;
  const looks = LOOKS[eyes].filter(([, gap]) => gap > 0 || !stepping);
  const hasCat = ([, , , mouth]) => mouth > 4;
  const heads = (stepping ? SHAPES.steps : SHAPES.heads)[head]?.length;
  const { over, variants: { length: variants } = [] } = accessories[accessory] ?? {};
  const upright = () => {
    if (head === 2) return DYED[DYED_HAIR - accessory].patterns * SHAPES.haircuts.filter(canDye).length * DYES_EACH * looks.length;
    if (accessory === CAT_MOUTH) return roomy(1, 11) * looks.filter(hasCat).length;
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
    const accessory = extra === null ? NOTHING : extra === 'cat mouth' ? CAT_MOUTH : dye < 0 ? thing(extra) : DYED_HAIR - dye;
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
  sets: sets.map(({ chances, ranks }) => ({ ...chances, ranks })),
  blocks: blocks.map(({ accessory, ...b }) => ({
    ...b,
    ...(accessory === CAT_MOUTH ? { catMouth: true } : accessory === NOTHING ? {} : accessory < 0 ? { dyed: dyed({ accessory }) } : { accessory }),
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
const quote = (s) => `'${s}'`;
const double = (s) => `"${s}"`;
const hex = (c) => '0x' + c;
/** A small number as one character, counting from the character 0. */
const character = (n) => {
  if (n > 42) throw new Error('One character goes up to 42'); // after that comes a backslash
  return String.fromCharCode(48 + n);
};
const characters = (list) => list.map(character).join('');
const ABOUT = {
  salt: 'The starting number. It goes in front of every text before hashing.',
  haircuts: 'The row where the face starts, for each column. These are for a Peek that wears nothing.',
  heads: 'The same for heads that can wear glasses, without ears or tufts and with them. The last also wear nothing.',
  high: 'From this eared head on, the eyes stay below the ears.',
  steps: 'Stepping in from the left, for the first 10 columns, without ears or tufts and with them.',
  cuts: 'Under an accessory.',
  looks: 'Eyes, gap, cheeks and mouth, for each choice of eyes.',
  accessories: 'What a Peek can wear. A letter in the picture is a colour of its own, a dot shows what is below.',
  ninja: 'The one that covers all but the eyes.',
  dyes: 'The dyes for hair.',
  dyeOf: 'The dyes of each colour pair, as positions in that list. There are four, and one more if the first is white.',
  dyed: 'How hair is dyed, and how many patterns there are for each haircut.',
  sets: 'How many sets of designs there are.',
  usual: 'The set for a call that does not ask for one. It stays the same until a new major version.',
  count: 'How many different Peeks there are.',
  chances: 'For each set, the chances of every pose, wear, head and eyes, out of 1,000.',
  blocks: 'A block is one drawing in a range of colour pairs. They are in the order of their numbers.',
  poses: 'Which way a Peek looks in.',
  wear: 'How special the thing is that a Peek wears.',
  headParts: 'The kinds of head.',
  eyes: 'The kinds of eyes.',
  ranks: 'The ranks, from the most common to the rarest.',
  walks: 'A walk goes over all Peeks of one set, rank and range of colours. Every step changes the face and the hair.',
  quotas: 'For each set, how many of every 10,000 ids that count up get each rank.',
};
const ABOUT_PARTS = { POSES: ABOUT.poses, WEAR: ABOUT.wear, HEADS: ABOUT.headParts, EYES: ABOUT.eyes };
const chanceLists = SETS.map((set) => Object.values(set).map((list) => list.map((p) => p.chance)));
const quotas = sets.map((set) => set.ranks.map((r) => r.quota));
const WALK = ['set', 'rank', 'firstPair', 'pairs', 'pairStep', 'faces', 'faceStep'];
const steps = SHAPES.steps;

// The web package is downloaded, so its tables are packed to come out small after gzip.
const packed = ([colours, pairs]) => quote(colours.join('') + (pairs.length ? ' ' + characters(pairs) : ''));
const column = (i) => {
  const all = COLOURS.map((row) => row[i]);
  const colours = [...new Set(all)];
  return packed([colours, all.map((c) => colours.indexOf(c))]);
};
/** The same shape at other heights is written once: the highest, a space, and how far down each of them is. */
const heights = new Map();
for (const shape of SHAPES.haircuts) {
  const last = [...heights].at(-1);
  const down = last && Number(shape[0]) - Number(last[0][0]);
  if (down > 0 && [...shape].every((row, x) => row - last[0][x] === down)) last[1].push(down);
  else heights.set(shape, [0]);
}
const runs = [];
for (const b of blocks) {
  const run = [b.set, b.firstPair, b.pairs, b.named].join(', ');
  if (runs.at(-1)?.run === run) runs.at(-1).count++;
  else runs.push({ run, count: 1 });
}
runs.forEach(({ run, count }, i) => (runs[i] = `[${count}, ${run}]`));
const list = (items, per = 1) => `[\n${lines(items, per, '  ')}]`;
const js = (about, declaration) => `/** ${about} */\nexport const ${declaration};\n`;
writeFileSync(
  path('js/src/tables.ts'),
  [
    '// Written by design/settle.mjs. Do not change it by hand.\n',
    js(ABOUT.salt, `SALT = ${quote(SALT)}`),
    `export const PAIR_COUNT = ${COLOURS.length};`,
    js(
      'Hair, face, ink, cheek and tongue. Each line has all the different colours, a space, and one character per pair\n * that says which one it takes, counting from the character 0.',
      `COLOURS = ${list([0, 1, 2, 3, 4].map(column))}`,
    ),
    js(`${ABOUT.haircuts}\n * After the space come the heights: each is this many rows further down.`, `HAIRCUT_SHAPES = ${list([...heights].map(([shape, down]) => quote(`${shape} ${down.join('')}`)), 6)}`),
    js(ABOUT.heads, `HEAD_SHAPES = ${list(SHAPES.heads.map((l) => `[\n${lines(l.map(quote), 6, '    ')}  ]`))}`),
    js(ABOUT.high, `FIRST_HIGH_HEAD = ${SHAPES.firstHighHead}`),
    js(ABOUT.steps, `STEP_SHAPES = ${list(steps.map((l) => `[${l.map(quote).join(', ')}]`))}`),
    js(ABOUT.cuts, `CUTS = ${list(SHAPES.cuts.map(quote), 6)}`),
    js(ABOUT.looks, `LOOKS = ${list(looks.map((l) => (l.length > 1 ? `'${l.join(' ')}'` : quote(l[0]))))}`),
    `export interface Accessory {
  name: string;
  /** If it goes over the eyes: 1 for glasses with a crooked smile below, 2 for other glasses, 3 for an eye patch. */
  over?: number;
  picture: string;
  /** The picture for stepping in, if that is another one. */
  stepping?: string;
  /** For each variant, the tracks that give the letters their colours. */
  variants: readonly (readonly number[])[];
}`,
    js(ABOUT.accessories, `ACCESSORIES: readonly Accessory[] = ${list(accessories.map((a) => {
      const picture = (key) => a[key] ? `\n    ${key}:\n${rowsOf(a[key]).map((r) => `      '${r}'`).join(' +\n')},` : '';
      return `{\n    name: ${quote(a.name)},${a.over ? `\n    over: ${a.over},` : ''}${picture('picture')}${picture('stepping')}\n    variants: ${JSON.stringify(a.variants).replaceAll(',', ', ')},\n  }`;
    }))}`),
    js(ABOUT.ninja, `NINJA = ${ninja}`),
    js('The colours of accessories, written like COLOURS. One without a space is the same for every pair.', `TRACKS = ${list(allTracks.map(packed))}`),
    js(ABOUT.dyes, `DYES = ${quote(DYES.join(' '))}`),
    js(ABOUT.dyeOf, `DYE_OF =\n  ${quote(DYE_OF.join(' '))}`),
    js(ABOUT.dyed, `DYED = ${list(DYED.map((d) => `[${quote(d.name)}, ${d.patterns}]`))} as const`),
    js(ABOUT.sets, `NEWEST_SET = ${SETS.length}`),
    js(ABOUT.usual, `DEFAULT_SET = ${DEFAULT_SET}`),
    js(ABOUT.count, `PEEK_COUNT = ${peeks}`),
    js(ABOUT.chances, `CHANCES = ${list(chanceLists.map((l) => `[${l.map((c) => `[${c.join(', ')}]`).join(', ')}]`))}`),
    js(`${ABOUT.blocks}\n * One digit per block for its pose, wear, head and eyes.`, `BLOCK_PARTS = ${list([0, 1, 2, 3].map((i) => quote(blocks.map((b) => b.parts[i]).join(''))))}`),
    js('One character per block for its accessory, counting from the character 0. A dash is nothing, a dot is a cat mouth.\n * The characters , + * ) are the four in DYED.', `BLOCK_ACCESSORIES =\n  ${quote(blocks.map((b) => (b.accessory === CAT_MOUTH ? '.' : b.accessory === NOTHING ? '-' : b.accessory < 0 ? ',+*)'[dyed(b)] : character(b.accessory))).join(''))}`),
    js('When blocks have the same parts, one with twice the weight comes up twice as often.', `BLOCK_WEIGHTS =\n  ${quote(blocks.map((b) => b.weight).join(''))}`),
    js('The stars of every Peek in a block.', `BLOCK_STARS =\n  ${quote(characters(blocks.map((b) => b.stars)))}`),
    js('The number of faces of each block.', `BLOCK_FACES = ${list(blocks.map((b) => b.faces), 20)}`),
    js('How many blocks in a row have this set, this first pair, this many pairs, and this many that can be given by name.', `BLOCK_RUNS = ${list(runs)} as const`),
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
    js(`${ABOUT.walks}\n * The numbers are: ${WALK.join(', ')}.`, `WALKS = ${list(walks.map((w) => `[${WALK.map((key) => w[key]).join(', ')}]`))} as const`),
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
    'use crate::{Accessory, Block, Extra, Over, Part, Rank, Track, Walk};\n',
    rust(ABOUT.salt, `pub(crate) const SALT: &str = "${SALT}"`),
    rust('Hair, face, ink, cheek and tongue of every pair.', `pub(crate) static COLOURS: [[u32; 5]; ${COLOURS.length}] = ${array(COLOURS.map((r) => `[${r.map(hex).join(', ')}]`))}`),
    rust(ABOUT.haircuts, `pub(crate) static HAIRCUTS: [&[u8; 12]; ${SHAPES.haircuts.length}] = ${shapesIn(SHAPES.haircuts)}`),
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
    rust(ABOUT.sets, `pub(crate) const NEWEST_SET: u32 = ${SETS.length}`),
    rust(ABOUT.usual, `pub(crate) const DEFAULT_SET: u32 = ${DEFAULT_SET}`),
    rust(ABOUT.count, `pub(crate) const COUNT: u32 = ${peeks}`),
    rust(ABOUT.chances, `pub(crate) static CHANCES: [[&[u32]; 4]; ${SETS.length}] = ${array(chanceLists.map((l) => `[${l.map((c) => `&[${c.join(', ')}]`).join(', ')}]`))}`),
    rust(ABOUT.blocks, `pub(crate) static BLOCKS: [Block; ${blocks.length}] = ${array(blocks.map((b) => `Block { set: ${b.set}, parts: [${b.parts.join(', ')}], extra: ${b.accessory === CAT_MOUTH ? 'Extra::CatMouth' : b.accessory === NOTHING ? 'Extra::Nothing' : b.accessory < 0 ? `Extra::Dyed(${dyed(b)})` : `Extra::Accessory(${b.accessory})`}, weight: ${b.weight}, stars: ${b.stars}, start: ${b.start}, faces: ${b.faces}, first_pair: ${b.firstPair}, pairs: ${b.pairs}, named: ${b.named} }`))}`),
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
    python(ABOUT.sets, `NEWEST_SET = ${SETS.length}`),
    python(ABOUT.usual, `DEFAULT_SET = ${DEFAULT_SET}`),
    python(ABOUT.count, `COUNT = ${peeks}`),
    python(ABOUT.chances, `CHANCES = ${tupled(chanceLists.map((l) => tuple(l.map(tuple))))}`),
    python(`${ABOUT.blocks}\n# Set, pose, wear, head, eyes, accessory (-1 is nothing, -2 a cat mouth, -4 and below the ones in DYED), weight, stars,\n# first number, faces, first pair, pairs, and pairs that can be given by name.`, `BLOCKS = ${tupled(blocks.map((b) => tuple([b.set, ...b.parts, b.accessory, b.weight, b.stars, b.start, b.faces, b.firstPair, b.pairs, b.named])), 2)}`),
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
