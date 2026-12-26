// Turns the design into everything that depends on it. Run it after a change to drawing.mjs:
//
//   node design/settle.mjs
//
// It writes the tables of the spec. Once v1 is released, it must never change a line that was already there.
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import {
  ACCESSORIES, COLOURS, LIGHT_PAIRS, LOOKS, PARTS, SALT, SHAPES, fitting,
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
