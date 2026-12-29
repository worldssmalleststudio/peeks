import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { BLOCKS, SETS, roomsOf } from './helpers.js';
import { EYES, HEADS, PAIRS, PEEK_COUNT, POSES, RANKS, WEAR, pairsOf, peekNumber } from '../dist/index.js';

const read = (path) => readFileSync(new URL('../../' + path, import.meta.url), 'utf8');
const say = (n) => n.toLocaleString('en');
const faces = BLOCKS.reduce((sum, b) => sum + b.faces, 0);

test('the documents have the right numbers', () => {
  const expect = (path, ...facts) => {
    const text = read(path);
    for (const fact of facts) assert.ok(text.includes(fact), `${path} should say ${fact}`);
  };
  const mia = String(peekNumber('mia@example.com'));
  for (const path of ['js/README.md', 'rust/README.md', 'python/README.md']) {
    expect(path, `${say(PEEK_COUNT)} of them`, `the ${PAIRS.length} colour pairs`, mia);
  }
  expect('README.md', `**${say(PEEK_COUNT)} different Peeks:** ${say(faces)} faces, in ${PAIRS.length} colour pairs`, mia);
  assert.equal(pairsOf(+mia).length, PAIRS.length, 'the documents show this one in every pair');
  // The chances of set 1: how many ids are all different, and how likely two people match.
  const rooms = roomsOf(1);
  const ids = Math.min(...SETS[0].map((chance, kind) => Math.floor(rooms[kind] / chance))) * 10_000;
  const match = SETS[0].reduce((sum, chance, kind) => sum + (chance / 10_000) ** 2 / rooms[kind], 0);
  expect('website/kit.js', `const FACES = ${faces}, IDS = ${ids}, MATCH = ${match.toPrecision(3)};`);
  expect('README.md', `first\n${say(ids)} ids all get different Peeks`, `1 in ${Math.round(1 / match / 1e6)} million to match`);
  for (const { name, stars, chance } of [POSES, WEAR, HEADS, EYES].flat()) {
    const row = read('README.md').split('\n').find((line) => line.includes(`| ${name}`));
    assert.ok(row?.endsWith(`| ${+(chance / 10).toPrecision(2)} in 100 | ${stars} |`), name);
  }
  for (const { name, chance, room } of RANKS) {
    assert.match(read('README.md'), new RegExp(`\\| ${name} \\|.*\\| ${+(chance / 10).toPrecision(2)} in 100 \\| ${say(room)} \\|`));
  }
  expect('spec/SPEC.md', `There are ${say(PEEK_COUNT)} Peeks`, `together, there are ${faces}.`);
});

test('the example without installing is the same everywhere, with the version of this package', () => {
  const { version } = JSON.parse(read('js/package.json'));
  const kit = read('website/kit.js');
  assert.equal(kit.match(/const VERSION = '(.+?)'/)?.[1], version, 'website/kit.js');
  const example = kit.match(/const CDN = `(.+?)`;/s)[1].replace('${VERSION}', version);
  for (const path of ['README.md', 'js/README.md']) assert.ok(read(path).includes('```html\n' + example + '\n```'), path);
});
