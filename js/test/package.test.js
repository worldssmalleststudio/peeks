// What people really get: packs the package as for npm, unpacks it, and looks at that.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { cpSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const js = fileURLToPath(new URL('..', import.meta.url));
const app = mkdtempSync(join(tmpdir(), 'peeks-package-'));
after(() => rmSync(app, { recursive: true, force: true }));

// Windows can only start npm through a shell. Some versions of npm give a list here, and others an object.
const packed = execFileSync('npm pack --json --ignore-scripts', {
  cwd: js, shell: true, stdio: ['ignore', 'pipe', 'ignore'], env: { ...process.env, npm_config_pack_destination: app },
});
const [{ filename, size, unpackedSize }] = Object.values(JSON.parse(packed));
const root = join(app, 'node_modules/@worldssmalleststudio/peeks');
execFileSync('tar', ['-xzf', filename], { cwd: app }); // it unpacks to a folder with the name package
cpSync(join(app, 'package'), root, { recursive: true });

const load = (name) => import(pathToFileURL(join(root, `dist/${name}.js`)));
const read = (name) => readFileSync(join(root, name), 'utf8');

// With a little room. If new drawings need more, raise the limits in the same change.
test('the package stays small', (t) => {
  t.diagnostic(`${size} bytes to download, ${unpackedSize} unpacked`);
  assert.ok(size <= 27_700, `${size} bytes to download`);
  assert.ok(unpackedSize <= 70_700, `${unpackedSize} bytes unpacked`);
});

test('it has the licences, the README and the entry points, and no types of what is inside', () => {
  const files = readdirSync(root);
  for (const name of ['LICENSE-APACHE', 'LICENSE-MIT', 'README.md', 'package.json']) assert.ok(files.includes(name), name);
  const types = readdirSync(join(root, 'dist')).filter((name) => name.endsWith('.d.ts'));
  assert.deepEqual(types.sort(), ['index.d.ts', 'motion.d.ts', 'react.d.ts']);
  for (const name of ['index', 'motion', 'react']) {
    const text = read(`dist/${name}.d.ts`);
    assert.doesNotMatch(text, /BLOCKS|PICTURES|blockOf|svgOf|\.\/(?!index\.js)/, name);
  }
});

test('only the file that moves things is for the browser alone', () => {
  assert.match(read('dist/react-motion.js'), /^["']use client["'];/);
  assert.match(read('dist/react-motion.js'), /import\(["']\.\/motion\.js["']\)/);
  for (const name of ['index', 'motion', 'react']) assert.doesNotMatch(read(`dist/${name}.js`), /use client/);
  assert.match(read('dist/react.js'), /from ?["']\.\/react-motion\.js["']/);
});

const NAMES = {
  index: [
    'EYES', 'HEADS', 'NEWEST_SET', 'PAIRS', 'PEEK_COUNT', 'POSES', 'RANKS', 'WEAR', 'candidates', 'isPeekNumber', 'nextFree',
    'onFace', 'pairOf', 'pairsOf', 'partsOf', 'peekDataUrl', 'peekEdge', 'peekNumber', 'peekNumberFromId', 'peekPixels', 'peekSvg',
    'rankOf', 'setFor', 'starsOf', 'wears', 'withPair',
  ],
  motion: [
    'DUCK_MS', 'HIDDEN', 'HOP_MS', 'SLIDE_MS', 'SLIDE_MS_PER_PIXEL', 'SLIDE_OVERSHOOT', 'drawAt', 'movePeek', 'peekFrame',
    'peekMotion', 'peekMovingSvg',
  ],
};
test('it exports what it should, and works', async () => {
  for (const [name, expected] of Object.entries(NAMES)) assert.deepEqual(Object.keys(await load(name)).sort(), expected);
  const { peekNumber, peekSvg } = await load('index');
  const { svg } = JSON.parse(readFileSync(new URL('../../spec/vectors.json', import.meta.url), 'utf8'));
  assert.equal(peekNumber('mia@example.com', 1), svg[0].number);
  assert.equal(peekSvg(svg[0].number, svg[0]), svg[0].svg);
});

test('its types are right for an app, with every comment', () => {
  const values = (name) => `import { ${NAMES[name].join(', ')} } from '@worldssmalleststudio/peeks${name === 'index' ? '' : '/' + name}';\n[${NAMES[name].join(', ')}];\n`;
  writeFileSync(
    join(app, 'app.ts'),
    `${values('index')}${values('motion')}
import type { Edge, Pair, Part, Parts, Rank, SvgOptions } from '@worldssmalleststudio/peeks';
import type { PeekMotion } from '@worldssmalleststudio/peeks/motion';
import { Peek, type PeekProps } from '@worldssmalleststudio/peeks/react';
export const props: PeekProps = { name: 'mia', set: 1, size: 48, title: 'Mia', motion: 'hop', className: 'round' };
export const all: [Edge, Pair, Part, Parts, Rank, SvgOptions, PeekMotion | undefined, string] =
  [peekEdge(1), PAIRS[0]!, POSES[0]!, partsOf(1), RANKS[0]!, { size: 1 }, undefined, drawAt(1, 0).colours[0]!];
export const element = Peek(props);
// @ts-expect-error a name or a number, not both
export const both: PeekProps = { name: 'mia', number: 1 };
// @ts-expect-error it is text
peekNumber(1);
`,
  );
  const compilerOptions = {
    target: 'es2022', lib: ['es2023', 'dom'], module: 'nodenext', strict: true, noUncheckedIndexedAccess: true, noEmit: true,
    types: [],
  };
  for (const name of ['@types/react', 'csstype']) cpSync(join(js, 'node_modules', name), join(app, 'node_modules', name), { recursive: true });
  writeFileSync(join(app, 'package.json'), '{"type":"module"}');
  writeFileSync(join(app, 'tsconfig.json'), JSON.stringify({ compilerOptions, files: ['app.ts'] }));
  const tsc = join(js, 'node_modules/typescript/bin/tsc');
  try {
    execFileSync(process.execPath, [tsc, '-p', app], { encoding: 'utf8' });
  } catch (error) {
    assert.fail(error.stdout);
  }
  for (const [, name] of read('dist/index.d.ts').matchAll(/^export declare function (\w+)/gm)) {
    assert.match(read('dist/index.d.ts'), new RegExp(`\\*/\\nexport declare function ${name}\\b`), `${name} has a comment`);
  }
});
