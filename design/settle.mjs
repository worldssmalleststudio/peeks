// Turns the design into everything that depends on it. Run it after a change to drawing.mjs:
//
//   node design/settle.mjs
//
// It writes the tables of the spec and of all three packages, the test vectors, and the picture in the README. Once v1 is
// released, it must never change a line that was already there.
import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import {
  ACCESSORIES, COLOURS, LIGHT_PAIRS, LOOKS, PARTS, RANKS, SALT, SHAPES, fitting, rankOfStars,
} from './drawing.mjs';

const path = (p) => fileURLToPath(new URL('../' + p, import.meta.url));
const light = LIGHT_PAIRS.length;
const indexIn = (list, item) => (list.includes(item) ? list.indexOf(item) : list.push(item) - 1);

// ---------- accessories ----------

// In a finished picture, cells that always change colour together share a letter. A track has the colour of that letter
// for every pair: the different colours, and which one each pair takes.
const tracks = [];
const trackOf = (list) => {
  const colours = [...new Set(list)];
  return indexIn(tracks, JSON.stringify([colours, colours.length > 1 ? list.map((c) => colours.indexOf(c)) : []]));
};
const accessories = ACCESSORIES.map(({ name, variants, colours, picture, stepping }) => {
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
    picture: pictures[0],
    stepping: pictures[1],
    variants: drawn.map((_, variant) => letters.map((l) => trackOf(JSON.parse(l)[variant]))),
  };
});
const allTracks = tracks.map((t) => JSON.parse(t));
const maxColours = 5 + Math.max(...accessories.map((a) => a.variants[0].length));
if (maxColours > 16) throw new Error('A picture may have 16 colours at most, for PNG');
const thing = (name) => accessories.findIndex((a) => a.name === name);
const [ninja, glasses] = [thing('ninja'), ACCESSORIES.findIndex((a) => a.on === 'head')];
if (ACCESSORIES.slice(glasses).some((a) => a.on !== 'head')) throw new Error('Glasses come last');

// ---------- kinds ----------

// A kind is every face with the same parts and accessory. The number of faces is the product of its digits, see SPEC.md.
const roomy = SHAPES.haircuts.filter((shape) => Math.max(...shape.slice(3, 9)) < 7);
const kinds = [];
let faces = 0;
const each = (list, run) => list.forEach((_, i) => run(i));
each(PARTS.POSES, (pose) => each(PARTS.WEAR, (wear) => each(PARTS.HEADS, (head) => each(PARTS.EYES, (eyes) => {
  if (fitting(pose, wear, head, eyes).join() !== [pose, wear, head, eyes].join()) return;
  const stepping = pose === 3;
  const looks = LOOKS[eyes].filter(([, gap]) => gap > 0 || !stepping).length;
  const heads = (stepping ? SHAPES.steps : SHAPES.heads)[head].length;
  const add = (accessory, size) => {
    size *= [1, 2, 1, 4][pose];
    const stars = Object.values(PARTS).reduce((sum, list, i) => sum + list[[pose, wear, head, eyes][i]].stars, 0);
    kinds.push({ parts: [pose, wear, head, eyes], accessory, start: faces, size, stars });
    faces += size;
  };
  if (!wear) {
    if (stepping) add(-1, heads * (eyes ? 2 : 3) * 3 * 2 * 2);
    else if (head) add(-1, heads * 3 * looks);
    else add(-1, (eyes === 2 ? roomy : SHAPES.haircuts).length * looks);
  }
  ACCESSORIES.forEach((a, i) => {
    if (a.wear !== wear) return;
    if (i >= glasses) {
      if (!eyes && (a.stepping || !stepping)) add(i, heads * 9);
    } else if (head || (i === ninja && eyes !== 1)) {
      return;
    } else if (i === ninja) {
      add(i, a.variants * LOOKS[1].filter(([, , cheeks, mouth]) => !cheeks && mouth === 1).length);
    } else {
      add(i, SHAPES.cuts.length * a.variants * looks);
    }
  });
}))));

// ---------- ranks ----------

// The chance of every kind, in millionths of a millionth, so the sums are exact.
for (const k of kinds) k.weight = 0;
PARTS.POSES.forEach((P, pose) => PARTS.WEAR.forEach((W, wear) => PARTS.HEADS.forEach((H, head) => PARTS.EYES.forEach((E, eyes) => {
  const parts = fitting(pose, wear, head, eyes).join();
  const fits = kinds.filter((k) => k.parts.join() === parts);
  for (const k of fits) k.weight += (P.chance * W.chance * H.chance * E.chance) / fits.length;
}))));

const gcd = (a, b) => (b ? gcd(b, a % b) : a);
const BLOCK = 10_000;
const ranks = RANKS.map((name, i) => {
  const mine = kinds.filter((k) => rankOfStars(k.stars) === i);
  const add = (key) => mine.reduce((sum, k) => sum + k[key], 0);
  const [chance, size] = [Math.round(add('weight')) / 1e9, add('size')];
  // How far nextFree goes over the faces of this rank. Near the golden ratio, every few faces are far apart.
  let step = Math.round(size / ((1 + Math.sqrt(5)) / 2));
  while (gcd(step, size) !== 1) step++;
  return { name, chance, room: size * light, step, quota: Math.floor((chance * BLOCK) / 1000) };
});
// How many of every 10,000 ids that count up get each rank. What is lost by rounding down goes to the largest rests.
const rest = (r) => (r.chance * BLOCK) / 1000 - Math.floor((r.chance * BLOCK) / 1000);
const missing = BLOCK - ranks.reduce((sum, r) => sum + r.quota, 0);
for (const r of [...ranks].sort((a, b) => rest(b) - rest(a)).slice(0, missing)) r.quota++;

// How far nextFree goes over the light pairs. One step has to change the hair, and so do two, three and four. Of the
// steps that manage that, take the one whose hair colours stay furthest apart, by a usual measure for the eye.
const channels = (c) => [0, 2, 4].map((i) => parseInt(c.slice(i, i + 2), 16));
function distance(a, b) {
  const [[r, g, b1], [r2, g2, b2]] = [channels(a), channels(b)];
  const mean = (r + r2) / 2;
  return Math.sqrt((2 + mean / 256) * (r - r2) ** 2 + 4 * (g - g2) ** 2 + (2 + (255 - mean) / 256) * (b1 - b2) ** 2);
}
const hairStep = (step, times) =>
  Array.from({ length: light }, (_, i) => distance(COLOURS[i][0], COLOURS[(i + step * times) % light][0]));
const [{ step: pairStep, least }] = Array.from({ length: light - 1 }, (_, i) => i + 1)
  .filter((step) => gcd(step, light) === 1)
  .map((step) => ({
    step,
    least: Math.min(...[1, 2, 3, 4].flatMap((times) => hairStep(step, times))),
    first: hairStep(step, 1).reduce((a, b) => a + b),
  }))
  .sort((a, b) => b.least - a.least || b.first - a.first || a.step - b.step);
if (!least) throw new Error('No step over the colour pairs changes the hair every time');

// ---------- the tables of the spec ----------

const looks = LOOKS.map((list) => list.map((look) => look.join('')));
const rowsOf = (picture) => picture.match(/.{12}/g);
const spec = {
  salt: SALT,
  lightPairs: light,
  colours: COLOURS.map((row) => row.join(' ')),
  haircuts: SHAPES.haircuts,
  heads: SHAPES.heads,
  firstHighHead: SHAPES.firstHighHead,
  steps: SHAPES.steps,
  cuts: SHAPES.cuts,
  looks,
  accessories: accessories.map(({ name, picture, stepping, variants }) => ({
    name, picture: rowsOf(picture), ...(stepping && { stepping: rowsOf(stepping) }), variants,
  })),
  tracks: allTracks.map(([colours, pairs]) => ({ colours, pairs })),
  ninja,
  glasses,
  parts: PARTS,
  kinds: kinds.map((k) => ({ parts: k.parts, accessory: k.accessory < 0 ? null : k.accessory, start: k.start, faces: k.size, stars: k.stars })),
  ranks,
  pairStep,
};
/** JSON with everything short on one line. */
function json(value, indent = '') {
  const line = JSON.stringify(value);
  if (typeof value !== 'object' || !value || line.length < 110 || value.every?.((v) => typeof v === 'number')) return line;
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
  light: 'Names only get the pairs before this one: a light face with darker hair. The rest are for choosing.',
  salt: 'Goes in front of every text before hashing.',
  haircuts: 'The row where the face starts, for each column. These are for a Peek that wears nothing.',
  heads: 'The same for heads that can wear glasses, without ears or tufts and with them. The last also wear nothing.',
  high: 'From this eared head on, the eyes stay below the ears.',
  steps: 'Stepping in from the left, for the first 10 columns, without ears or tufts and with them.',
  cuts: 'Under an accessory.',
  looks: 'Eyes, gap, cheeks and mouth, for each choice of eyes.',
  accessories: 'What a Peek can wear. A letter in the picture is a colour of its own, a dot shows what is below.',
  ninja: 'The one that covers all but the eyes.',
  glasses: 'From this one on they are glasses, which go on any head and hide the eyes.',
  kinds: 'Every face with the same parts and accessory is one kind. They are in the order of their faces.',
  poses: 'Which way a Peek looks in.',
  wear: 'How special the thing is that a Peek wears.',
  headParts: 'The kinds of head.',
  eyes: 'The kinds of eyes.',
  ranks: 'The ranks, from the most common to the rarest.',
  pairStep: 'How far to go over the light pairs for the next free Peek. The hair always gets another colour.',
  faceSteps: 'How far to go over the faces of each rank. It shares no factor with their number, so none is skipped.',
  quotas: 'How many of every 10,000 ids that count up get each rank.',
};
const partLists = [
  ['POSES', ABOUT.poses], ['WEAR', ABOUT.wear], ['HEADS', ABOUT.headParts], ['EYES', ABOUT.eyes],
].map(([name, about]) => [name, about, PARTS[name]]);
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
const list = (items, per = 1) => `[\n${lines(items, per, '  ')}]`;
const js = (about, declaration) => `/** ${about} */\nexport const ${declaration};\n`;
writeFileSync(
  path('js/src/tables.ts'),
  [
    '// Written by design/settle.mjs. Do not change it by hand.\n',
    js(ABOUT.salt, `SALT = ${quote(SALT)}`),
    `export const PAIR_COUNT = ${COLOURS.length};`,
    js(ABOUT.light, `LIGHT_PAIRS = ${light}`),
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
  picture: string;
  /** The picture for stepping in, if that is another one. */
  stepping?: string;
  /** For each variant, the tracks that give the letters their colours. */
  variants: readonly (readonly number[])[];
}`,
    js(ABOUT.accessories, `ACCESSORIES: readonly Accessory[] = ${list(accessories.map((a) => {
      const picture = (key) => a[key] ? `\n    ${key}:\n${rowsOf(a[key]).map((r) => `      '${r}'`).join(' +\n')},` : '';
      return `{\n    name: ${quote(a.name)},${picture('picture')}${picture('stepping')}\n    variants: ${JSON.stringify(a.variants).replaceAll(',', ', ')},\n  }`;
    }))}`),
    js(ABOUT.ninja, `NINJA = ${ninja}`),
    js(ABOUT.glasses, `FIRST_GLASSES = ${glasses}`),
    js('The colours of accessories, written like COLOURS. One without a space is the same for every pair.', `TRACKS = ${list(allTracks.map(packed))}`),
    js(`${ABOUT.kinds}\n * One digit per kind for its pose, wear, head and eyes.`, `KIND_PARTS = ${list([0, 1, 2, 3].map((i) => quote(kinds.map((k) => k.parts[i]).join(''))))}`),
    js('One character per kind for its accessory, counting from the character 0. A dash is nothing.', `KIND_ACCESSORIES =\n  ${quote(kinds.map((k) => (k.accessory < 0 ? '-' : character(k.accessory))).join(''))}`),
    js('The number of faces of each kind.', `KIND_SIZES = ${list(kinds.map((k) => k.size), 20)}`),
    js('The faces of all kinds. A number is `pair * FACES + face`.', `FACES = ${faces}`),
    `/** One choice for a part of a Peek. */
export interface Part {
  /** For people to read. It may be renamed, so compare positions in the lists, not names. */
  readonly name: string;
  /** Chances out of 1,000 that a text rolls it. A few combinations do not exist, and then one part gives way. */
  readonly chance: number;
  /** What it adds to the stars of a Peek. */
  readonly stars: number;
}`,
    ...partLists.map(([name, about, all]) => js(about, `${name}: readonly Part[] = ${list(all.map((p) => `{ name: ${quote(p.name)}, chance: ${p.chance}, stars: ${p.stars} }`))}`)),
    `/** How rare a Peek is. */
export interface Rank {
  /** For people to read. It may be renamed, so compare positions in \`RANKS\`, not names. */
  readonly name: string;
  /** Chances out of 1,000 that a text gets this rank. */
  readonly chance: number;
  /** How many Peeks of this rank can be given out: every face in every light colour pair. */
  readonly room: number;
}`,
    js(ABOUT.ranks, `RANKS: readonly Rank[] = ${list(ranks.map((r) => `{ name: ${quote(r.name)}, chance: ${r.chance}, room: ${r.room} }`))}`),
    js(ABOUT.pairStep, `PAIR_STEP = ${pairStep}`),
    js(ABOUT.faceSteps, `FACE_STEPS = [${ranks.map((r) => r.step).join(', ')}]`),
    js(ABOUT.quotas, `QUOTAS = [${ranks.map((r) => r.quota).join(', ')}]`),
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
    'use crate::{Accessory, Kind, Part, Rank, Track};\n',
    rust(ABOUT.salt, `pub(crate) const SALT: &str = "${SALT}"`),
    rust('How many colour pairs there are.', `pub(crate) const PAIR_COUNT: u32 = ${COLOURS.length}`),
    rust(ABOUT.light, `pub(crate) const LIGHT_PAIRS: u32 = ${light}`),
    rust('Hair, face, ink, cheek and tongue of every pair.', `pub(crate) static COLOURS: [[u32; 5]; ${COLOURS.length}] = ${array(COLOURS.map((r) => `[${r.map(hex).join(', ')}]`))}`),
    rust(ABOUT.haircuts, `pub(crate) static HAIRCUTS: [&[u8; 12]; ${SHAPES.haircuts.length}] = ${shapesIn(SHAPES.haircuts)}`),
    rust(ABOUT.heads, `pub(crate) static HEAD_SHAPES: [&[&[u8; 12]]; 2] = ${pairOfLists(SHAPES.heads)}`),
    rust(ABOUT.high, `pub(crate) const FIRST_HIGH_HEAD: usize = ${SHAPES.firstHighHead}`),
    rust(ABOUT.steps, `pub(crate) static STEP_SHAPES: [&[&[u8; 10]]; 2] = ${pairOfLists(steps)}`),
    rust(ABOUT.cuts, `pub(crate) static CUTS: [&[u8; 12]; ${SHAPES.cuts.length}] = ${shapesIn(SHAPES.cuts)}`),
    rust(ABOUT.looks, `pub(crate) static LOOKS: [&[[u8; 4]]; ${looks.length}] = [\n${LOOKS.map((l) => `    &[\n${lines(l.map((k) => `[${k.join(', ')}]`), 8, '        ')}    ],\n`).join('')}]`),
    rust(ABOUT.accessories, `pub(crate) static ACCESSORIES: [Accessory; ${accessories.length}] = [\n${accessories.map((a) => {
      const picture = (p) => `b"\\\n${rowsOf(p).map((r) => `            ${r}`).join('\\\n')}"`;
      return `    Accessory {\n        name: "${a.name}",\n        picture: ${picture(a.picture)},\n        stepping: ${a.stepping ? `Some(${picture(a.stepping)})` : 'None'},\n        variants: &[${a.variants.map((v) => `&[${v.join(', ')}]`).join(', ')}],\n    },\n`;
    }).join('')}]`),
    rust(ABOUT.ninja, `pub(crate) const NINJA: usize = ${ninja}`),
    rust(ABOUT.glasses, `pub(crate) const FIRST_GLASSES: usize = ${glasses}`),
    rust('The most colours one picture can have.', `pub(crate) const MAX_COLOURS: usize = ${maxColours}`),
    rust('The colours of accessories.', `pub(crate) static TRACKS: [Track; ${allTracks.length}] = [\n${allTracks.map(([colours, pairs]) => `    Track {\n        colours: &[${colours.map(hex).join(', ')}],\n        pairs: b"${characters(pairs)}",\n    },\n`).join('')}]`),
    rust(ABOUT.kinds, `pub(crate) static KINDS: [Kind; ${kinds.length}] = [\n${lines(kinds.map((k) => `Kind::new([${k.parts.join(', ')}], ${k.accessory < 0 ? 'None' : `Some(${k.accessory})`}, ${k.start}, ${k.size})`), 2, '    ')}]`),
    rust('The faces of all kinds. A number is `pair * FACES + face`.', `pub(crate) const FACES: u32 = ${faces}`),
    ...partLists.map(([name, about, all]) => rust(about, `pub static ${name}: [Part; ${all.length}] = ${array(all.map((p) => `Part { name: "${p.name}", chance: ${p.chance}, stars: ${p.stars} }`))}`)),
    rust(ABOUT.ranks, `pub static RANKS: [Rank; ${ranks.length}] = ${array(ranks.map((r) => `Rank { name: "${r.name}", chance: ${r.chance}, room: ${r.room} }`))}`),
    rust(ABOUT.pairStep, `pub(crate) const PAIR_STEP: u32 = ${pairStep}`),
    rust(ABOUT.faceSteps, `pub(crate) static FACE_STEPS: [u32; ${ranks.length}] = [${ranks.map((r) => r.step).join(', ')}]`),
    rust(ABOUT.quotas, `pub(crate) static QUOTAS: [u32; ${ranks.length}] = [${ranks.map((r) => r.quota).join(', ')}]`),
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
    python(ABOUT.light, `LIGHT_PAIRS = ${light}`),
    python('Hair, face, ink, cheek and tongue of every pair.', `COLOURS = ${tupled(COLOURS.map((r) => tuple(r.map(hex))))}`),
    python(ABOUT.haircuts, `HAIRCUTS = ${tupled(SHAPES.haircuts.map(double), 6)}`),
    python(ABOUT.heads, `HEAD_SHAPES = ${tupled(SHAPES.heads.map((l) => `(\n${lines(l.map(double), 6, '        ')}    )`))}`),
    python(ABOUT.high, `FIRST_HIGH_HEAD = ${SHAPES.firstHighHead}`),
    python(ABOUT.steps, `STEP_SHAPES = ${tupled(steps.map((l) => tuple(l.map(double))))}`),
    python(ABOUT.cuts, `CUTS = ${tupled(SHAPES.cuts.map(double), 6)}`),
    python(ABOUT.looks, `LOOKS = (\n${LOOKS.map((l) => `    (\n${lines(l.map(tuple), 8, '        ')}    ),\n`).join('')})`),
    python(
      `${ABOUT.accessories}\n# The name, the picture, the one for stepping in, and for each variant the tracks of its letters.`,
      `ACCESSORIES: tuple[tuple[str, str, str, tuple[tuple[int, ...], ...]], ...] = (\n${accessories.map((a) => {
        const picture = (p) => `        (\n${rowsOf(p).map((r) => `            "${r}"`).join('\n')}\n        ),\n`;
        return `    (\n        "${a.name}",\n${picture(a.picture)}${a.stepping ? picture(a.stepping) : '        "",\n'}        ${tuple(a.variants.map(tuple))},\n    ),\n`;
      }).join('')})`,
    ),
    python(ABOUT.ninja, `NINJA = ${ninja}`),
    python(ABOUT.glasses, `FIRST_GLASSES = ${glasses}`),
    python('The colours of accessories: one for everyone, or one per pair.', `TRACKS: tuple[tuple[int, ...], ...] = ${tupled(allTracks.map(([colours, pairs]) => tuple((pairs.length ? pairs.map((i) => colours[i]) : colours).map(hex))))}`),
    python(`${ABOUT.kinds}\n# Pose, wear, head, eyes, accessory, first face and number of faces.`, `KINDS: tuple[tuple[int, int, int, int, int | None, int, int], ...] = ${tupled(kinds.map((k) => tuple([...k.parts, k.accessory < 0 ? 'None' : k.accessory, k.start, k.size])), 4)}`),
    python('The faces of all kinds. A number is `pair * FACES + face`.', `FACES = ${faces}`),
    ...partLists.map(([name, about, all]) => python(`${about} Name, chance and stars.`, `${name} = ${tupled(all.map((p) => tuple([double(p.name), p.chance, p.stars])))}`)),
    python(`${ABOUT.ranks} Name, chance and room.`, `RANKS = ${tupled(ranks.map((r) => tuple([double(r.name), r.chance, r.room])))}`),
    python(ABOUT.pairStep, `PAIR_STEP = ${pairStep}`),
    python(ABOUT.faceSteps, `FACE_STEPS = ${tuple(ranks.map((r) => r.step))}`),
    python(ABOUT.quotas, `QUOTAS = ${tuple(ranks.map((r) => r.quota))}`),
  ].join('\n'),
);

// ---------- the vectors, and the picture in the README ----------

execFileSync('npm', ['run', 'vectors'], { cwd: path('js'), stdio: ['ignore', 'ignore', 'inherit'] });
const { PEEK_COUNT, peekNumber, peekSvg } = await import('../js/dist/index.js');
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
const clash = kinds.reduce((sum, k) => sum + (k.weight / 1e12) ** 2 / (k.size * light), 0); // for two people
const say = (n) => Math.round(n).toLocaleString('en');
console.log(`${say(PEEK_COUNT)} Peeks, ${say(faces)} faces, ${COLOURS.length} pairs, ${light} light, ${kinds.length} kinds`);
for (const r of ranks) console.log(`${r.name}: ${r.chance} in 1,000, room ${say(r.room)}, full at ${say(r.room / (r.chance / 1000))} people`);
console.log(`An even chance of a shared Peek at ${say(Math.sqrt((2 * Math.LN2) / clash))} people.`);
console.log(`No shared Peek for the first ${say(Math.min(...ranks.map((r) => Math.floor(r.room / r.quota))) * BLOCK)} ids that count up.`);
