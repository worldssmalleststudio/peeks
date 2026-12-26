// Writes spec/vectors.json. Once v1 is released, the only good reason to run this is to add cases: if a line
// that was already there changes, the code is wrong, not the file.
import { writeFileSync } from 'node:fs';
import { PAIRS, PEEK_COUNT, RANKS, WEAR, nextFree, partsOf, peekEdge, peekNumber, peekNumberFromId, peekPixels, peekSvg, rankOf } from '../dist/index.js';
import * as motion from '../dist/motion.js';
import { EDGES, describe, fnv, framesDigest, picture, sampleDigest, walk } from '../test/helpers.js';

const own = peekNumber('mia@example.com');
const faces = PEEK_COUNT / PAIRS.length;
const dark = PAIRS.findIndex((p) => p.dark);

const codes = Array.from({ length: 0x110000 }, (_, i) => i).filter((c) => c < 0xd800 || c > 0xdfff);
const characters = codes.map((c) => String.fromCodePoint(c));
const spaces = characters.filter((c) => c.trim() === '').join('');
// Capitals that came with Unicode 16 and 17. Whether a platform knows them depends on its age.
const NEW = /[\u1c89\ua7cb\ua7cc\ua7ce\ua7d2\ua7d4\ua7da\ua7dc\u{10d50}-\u{10d65}\u{16ea0}-\u{16eb8}]/u;
const capitals = characters.filter((c) => c.toLowerCase() !== c && !NEW.test(c)).join(' ');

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
].map(([note, input, repeat]) => ({ note, input, ...(repeat && { repeat }), number: peekNumber(input.repeat(repeat ?? 1)) }));

// Ids that count up, as [id, number]. The second row is around the point where the first rank is full.
const ids = [
  0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 9_999, 10_000, 10_001,
  999_999, 1_000_000, 1_000_998, 1_000_999, 1_001_000, 9_876_543,
  2 ** 32, 10_000 * 2 ** 32 + 5, Number.MAX_SAFE_INTEGER,
].map((id) => [id, peekNumberFromId(id)]);

// One Peek of every kind. The pairs go round, so every one is used.
const all = Array.from({ length: faces }, (_, face) => face);
const kinds = Map.groupBy(all, (face) => JSON.stringify(describe(face)));
const pictures = [...kinds.values()]
  .map((mine, i) => ((i * 13 + 5) % PAIRS.length) * faces + mine[(i * 7919) % mine.length])
  .map((number) => ({ number, ...describe(number), ...picture(number), svg: peekSvg(number) }));

const svg = [
  { number: own, size: 48 },
  { number: own, title: 'Mia' },
  { number: own, title: '' },
  { number: 0, size: 1, title: `<b>"Tom" & 'Jo'</b>` },
  { number: dark * faces, size: 100, title: 'bad \u0000\u0008\uffff, fine \t\n\u{1f600}' },
  { number: PEEK_COUNT - 1 },
].map((c) => ({ ...c, svg: peekSvg(c.number, c) }));

const scaled = [1, 7, 12, 16, 50, 96, 256].map((size) => ({
  number: own,
  size,
  digest: fnv(peekPixels(own, size)),
}));

// An ordinary Peek, a dark one, and one in the middle of the ranks. Offers are listed by their position.
const next = [];
const rare = all.find((face) => rankOf(face) === 2);
for (const number of [own, dark * faces + 7, 40 * faces + rare]) {
  const { room } = RANKS[rankOf(number)];
  const at = [0, 1, 2, dark - 1, dark, dark + 1, room - 1, room, room + 1];
  for (let i = 1; i <= 10; i++) at.push(i * 1_000_003);
  next.push({ number, ...(await walk(nextFree, number, at)) });
}

// How a Peek moves: the edge of every face, one frame to look at for each edge, and a digest of many more.
const timing = Object.fromEntries(Object.entries(motion).filter(([, value]) => typeof value === 'number'));
const edges = fnv(all.map((face) => EDGES.indexOf(peekEdge(face))));
const frames = EDGES.flatMap((edge) =>
  [5, -2].map((offset) => {
    const number = 3 * faces + all.findLast((face) => peekEdge(face) === edge && partsOf(face).wear !== WEAR[2]);
    return { number, edge, offset, ...picture(number, offset) };
  }),
);
const moving = { timing, edges, frames, digest: framesDigest(pictures.map((p) => p.number)) };

const file = { scheme: 'v1', count: PEEK_COUNT, sample: sampleDigest(), inputs, ids, pictures, svg, scaled, next, motion: moving };
writeFileSync(
  new URL('../../spec/vectors.json', import.meta.url),
  JSON.stringify(file, null, 1).replace(/\[\s+(\d+),\s+(\d+)\s+\]/g, '[$1, $2]') + '\n',
);
