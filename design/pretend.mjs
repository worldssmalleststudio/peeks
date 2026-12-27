// Shows that people keep their face when new designs come out:
//
//   node design/pretend.mjs
//
// It copies the project, adds a pretend set at the end there, and runs the tests of all three packages on that. They have
// fixed values for every released set. Then it compares what people have before and after.
import { spawn, execFileSync } from 'node:child_process';
import { appendFileSync, cpSync, mkdtempSync, readFileSync, rmSync, symlinkSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const here = fileURLToPath(new URL('..', import.meta.url));
const copy = mkdtempSync(join(tmpdir(), 'peeks-'));
const SKIP = ['node_modules', 'target', 'build', 'dist', '__pycache__', '.venv'];
for (const name of ['design', 'spec', 'assets', 'js', 'rust', 'python', 'README.md']) {
  cpSync(join(here, name), join(copy, name), { recursive: true, filter: (path) => !SKIP.includes(basename(path)) });
}
symlinkSync(join(here, 'js/node_modules'), join(copy, 'js/node_modules'), 'junction');

// A new hat, two new colour pairs for everybody with plain hair, and winks that come up twice as often.
appendFileSync(
  join(copy, 'design/drawing.mjs'),
  `
const pretend = structuredClone(SETS.at(-1));
pretend.EYES[0].chance -= 100;
pretend.EYES[1].chance += 100;
const next = SETS.push(pretend);
ACCESSORIES.push({
  name: 'pretend helmet', wear: 2, variants: 1, colours: hat([{ S: 'a9b4c6', W: WHITE, D: '6f7b91' }]),
  picture: ['WW........WW', '.WW.SSSS.WW.', '..WSSSSSSW..', '..SSSSSSSS..', '.DDDDDDDDDD.'],
});
for (const eyes of [0, 1, 3]) release(next, [0, 2, 0, eyes], 'pretend helmet', 1);
const added = COLOURS.push(light(['7a1fa2', 'fff3e4']), light(['0b6e4f', 'ffe9a8'])) - 2;
for (const extra of [null, 'cat mouth']) release(next, [0, 0, 0, 0], extra, 1, [added, 2, 2]);
`,
);
execFileSync(process.execPath, ['design/settle.mjs'], { cwd: copy, stdio: 'inherit' });

const run = (folder, command, ...args) =>
  new Promise((done, fail) => {
    const env = { ...process.env, CARGO_TARGET_DIR: join(copy, 'rust/target') };
    const child = spawn(command, args, { cwd: join(copy, folder), env, stdio: ['ignore', 'pipe', 'pipe'] });
    let out = '';
    for (const stream of [child.stdout, child.stderr]) stream.on('data', (text) => (out += text));
    child.on('error', fail);
    child.on('exit', (code) => (code ? fail(new Error(`${command} in ${folder}\n${out}`)) : done()));
  });
// Not the tests of the documents and of the sizes, which are about the real sets.
const web = ['api', 'draw', 'marks', 'motion', 'released', 'spread', 'vectors'].map((name) => `test/${name}.test.js`);
await run('js', process.execPath, '--test', '--test-concurrency=2', ...web);
await run('rust', 'cargo', 'test', '--locked', '--all-features');
await run('python', process.env.PYTHON ?? 'python3', '-m', 'unittest', 'discover', 'tests');
console.log('The tests of all three packages pass with one more set.');

const [before, after] = await Promise.all([here, copy].map((root) => import(pathToFileURL(join(root, 'js/dist/index.js')))));
const { NEWEST_SET } = before;
const looks = ({ peekPixels, wears, rankOf }, n) => [peekPixels(n), wears(n), rankOf(n)].join();
const changed = { 'saved numbers': 0, 'names from a set': 0, 'names without a set': 0, 'ids from a set': 0 };
for (let n = 0; n < before.PEEK_COUNT; n += 1009) if (looks(before, n) !== looks(after, n)) changed['saved numbers']++;
let fresh = 0;
for (let i = 0; i < 100_000; i++) {
  const name = `person${i}`;
  if (after.peekNumber(name) !== before.peekNumber(name)) changed['names without a set']++;
  for (let set = 1; set <= NEWEST_SET; set++) {
    if (after.peekNumber(name, set) !== before.peekNumber(name, set)) changed['names from a set']++;
    if (after.peekNumberFromId(i, set) !== before.peekNumberFromId(i, set)) changed['ids from a set']++;
  }
  if (after.peekNumber(name, NEWEST_SET + 1) >= before.PEEK_COUNT) fresh++;
}
// Everything in the test vectors is still there too, apart from the total. An SVG may list its colours in another order.
const read = (root) => JSON.parse(readFileSync(join(root, 'spec/vectors.json'), 'utf8'));
const [old, now] = [read(here), read(copy)];
const kept = (a, b) =>
  typeof a === 'object' && a ? Object.keys(a).every((key) => key === 'svg' || kept(a[key], b[key])) : a === b;
for (const key of ['inputs', 'ids', 'pictures', 'scaled', 'next', 'motion']) {
  if (!kept(old[key], now[key])) throw new Error(`${key} in the test vectors changed`);
}
console.log('Changed:', changed);
console.log(`New designs: ${fresh} of 100,000 names from the pretend set`);
if (Object.values(changed).some(Boolean) || !fresh) throw new Error('People would lose their face');
rmSync(copy, { recursive: true, force: true });
