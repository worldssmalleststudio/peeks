// Writes spec/vectors.json. Once a set is released, the only good reason to run this is to add something: if a value that
// was already there changes, the code is wrong, not the file. Only `count` grows with every set.
import { writeFileSync } from 'node:fs';
import { NEWEST_SET, PEEK_COUNT, nextFree, peekEdge, peekNumber, peekNumberFromId, peekPixels, peekSvg, rankOf } from '../dist/index.js';
import * as motion from '../dist/motion.js';
import { BLOCKS, EDGES, SETS, describe, facesOf, fnv, framesDigest, picture, roomsOf, timelines, walk } from '../test/helpers.js';

const own = peekNumber('mia@example.com', 1);
const sets = Array.from({ length: NEWEST_SET }, (_, i) => i + 1);
const first = BLOCKS.filter((b) => b.set === 1);
/** A number of a block, from the position of its pair and of its face. */
const numberIn = (block, pair, face) => block.start + (pair % block.pairs) * block.faces + (face % block.faces);
const [plain] = first;
const last = first.at(-1);
const lastNumber = numberIn(last, last.pairs - 1, last.faces - 1);

const codes = Array.from({ length: 0x110000 }, (_, i) => i).filter((c) => c < 0xd800 || c > 0xdfff);
const characters = codes.map((c) => String.fromCodePoint(c));
const spaces = characters.filter((c) => c.trim() === '').join('');
// Capitals that came with Unicode 16 and 17. Whether a platform knows them depends on its age.
const NEW = /[\u1c89\ua7cb\ua7cc\ua7ce\ua7d2\ua7d4\ua7da\ua7dc\u{10d50}-\u{10d65}\u{16ea0}-\u{16eb8}]/u;
const capitals = characters.filter((c) => c.toLowerCase() !== c && !NEW.test(c)).join(' ');

// Each has one number for every set.
const inputs = [
  ['empty', ''],
  ['only spaces, same as empty', ' \t\r\n\f '],
  ['email', 'mia@example.com'],
  ['same email, other case and spaces', '  Mia@Example.COM\n'],
  ['user id', 'user_01HZX3'],
  ['number as text', '42'],
  ['spaces inside are kept', 'Mia  Chen'],
  ['single space inside', 'Mia Chen'],
  ['accent, one code point', 'zo\u00eb'],
  ['accent, two code points: a different input', 'zoe\u0308'],
  ['capital accent, same as the small one', 'ZO\u00cb'],
  ['every capital letter there is', capitals],
  ['Turkish dotted I becomes two code points', '\u0130stanbul'],
  ['Kelvin sign becomes k', '\u212a'],
  ['Greek capital sigma at the end of a word', '\u039f\u0394\u039f\u03a3'],
  ['Greek capital sigma elsewhere', '\u03a3\u039f\u03a6\u0399\u0391 \u03a3 \u0391\u03a3\u0301. \u0391\u03a3\u0301\u0391 \u0391\u03a3\u{1f600}'],
  ['every kind of space is trimmed', `${spaces}mia${spaces}`],
  ['a byte order mark is trimmed', '\ufeffmia'],
  ['next line, U+0085, is not trimmed', '\u0085mia\u0085'],
  ['zero width space is not trimmed', '\u200bmia\u200b'],
  ['old Mongolian vowel separator is not trimmed', '\u180emia'],
  ['Hindi', '\u092a\u094d\u0930\u093f\u092f\u093e \u0936\u0930\u094d\u092e\u093e'],
  ['Arabic', '\u0641\u0627\u0637\u0645\u0629'],
  ['Japanese', '\u5065\u4e8c'],
  ['emoji', '\u{1f600}'],
  ['joined emoji', '\u{1f469}\u200d\u{1f680}'],
  ['nul character', 'a\u0000b'],
  ['very long', 'Long name \u0939 ', 10000],
].map(([note, input, repeat]) => ({ note, input, ...(repeat && { repeat }), numbers: sets.map((set) => peekNumber(input.repeat(repeat ?? 1), set)) }));

// Ids that count up, as the id and then its number in every set. After `full` a kind of that set is full.
const [full, ...later] = SETS.map((chances, i) => {
  const rooms = roomsOf(i + 1);
  return Math.min(...chances.map((chance, kind) => (chance ? Math.floor(rooms[kind] / chance) : Infinity))) * 10_000;
});
const ids = [
  0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 9_999, 10_000, 10_001,
  999_999, 1_000_000, full - 1, full, full + 9_999, 9_876_543,
  2 ** 32, 10_000 * 2 ** 32 + 5, Number.MAX_SAFE_INTEGER, ...later.flatMap((id) => [id - 1, id]),
].map((id) => [id, ...sets.map((set) => peekNumberFromId(id, set))]);

// One Peek of every block. The pairs go round, so every one is used.
const pictures = BLOCKS.map((block, i) => numberIn(block, i * 13 + 5, i * 7919)).map((number) => ({
  number, ...describe(number), ...picture(number), svg: peekSvg(number),
}));

const svg = [
  { number: own, size: 48 },
  { number: own, title: 'Mia' },
  { number: own, title: '' },
  { number: 0, size: 1, title: `<b>"Tom" & 'Jo'</b>` },
  { number: numberIn(plain, plain.named, 0), size: 100, title: 'bad \u0000\u0008\uffff, fine \t\n\u{1f600}' },
  { number: lastNumber },
].map((c) => ({ ...c, svg: peekSvg(c.number, c) }));

const scaled = [1, 7, 12, 16, 50, 96, 256].map((size) => ({
  number: own,
  size,
  digest: fnv(peekPixels(own, size)),
}));

// An ordinary Peek, a dark one, and the rarest. Offers are listed by their position. The first goes past the end of its rank,
// and the last past the end of its kind.
const room = roomsOf(1);
const starts = [
  [own, 1, room[0] + 1_000_000],
  [numberIn(plain, plain.named, 7), 1, 1_000_000],
  [numberIn(first.find((block) => rankOf(block.start) === 4), 40, 0), 1, 1_000_000],
];
for (const set of sets.slice(1)) for (const block of [plain, BLOCKS.find((b) => b.set === set)]) starts.push([numberIn(block, 9, 9), set, 1_000_000]);
const next = [];
for (const [number, set, limit] of starts) {
  const full = room[BLOCKS.findLast((b) => b.start <= number).kind];
  const at = [0, 1, 2, plain.named - 1, plain.named, plain.named + 1, 999, 99_999, full - 1, full, full + 1, limit - 1];
  next.push({ number, set, limit, ...(await walk(nextFree, number, set, [...new Set(at)].filter((i) => i < limit), limit)) });
}

// How a Peek moves: the edge of every face in set 1, one frame to look at for each edge, and a digest of many more.
const timing = Object.fromEntries(Object.entries(motion).filter(([, value]) => typeof value === 'number'));
const edges = fnv(facesOf(1, 5000).map((n) => EDGES.indexOf(peekEdge(n))));
const frames = EDGES.flatMap((edge) =>
  [5, -2].map((offset) => {
    const block = first.findLast((b) => b.parts[1] < 2 && [0, b.faces - 1].some((face) => peekEdge(b.start + face) === edge));
    const number = numberIn(block, 3, peekEdge(block.start) === edge ? 0 : block.faces - 1);
    return { number, edge, offset, ...picture(number, offset) };
  }),
);
const digest = framesDigest(first.map((block) => pictures[BLOCKS.indexOf(block)].number));
const moving = { timing, ...timelines(), edges, frames, digest };

const file = { count: PEEK_COUNT, inputs, ids, pictures, svg, scaled, next, motion: moving };
writeFileSync(
  new URL('../../spec/vectors.json', import.meta.url),
  JSON.stringify(file, null, 1).replace(/\[[\s\d,-]+\]/g, (list) => list.replace(/\s+/g, ' ').replace(/ ?([[\]]) ?/g, '$1')) + '\n',
);
