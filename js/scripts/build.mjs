// Makes dist/, which is what goes to npm, from build/. There `tsc` has written every module by itself, still readable, for
// the tests that look inside. In dist/ the code is bundled and minified, and each entry point has one file with its types.
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { basename } from 'node:path';
import { fileURLToPath } from 'node:url';
import { buildSync } from 'esbuild';
import { minify } from 'terser';

const path = (p) => fileURLToPath(new URL('../' + p, import.meta.url));
const ENTRIES = ['index', 'motion', 'react'];
rmSync(path('dist'), { recursive: true, force: true });

mkdirSync(path('dist'));

const { outputFiles } = buildSync({
  // react-motion stays a file of its own, because it starts with 'use client' and react.js must not.
  entryPoints: [...ENTRIES, 'react-motion'].map((name) => path(`build/${name}.js`)),
  external: ['react', './react-motion.js'],
  outdir: path('dist'),
  bundle: true,
  splitting: true, // what several of them need is in a file that they share
  chunkNames: '[hash]',
  // Names of our own that nobody outside sees, so they can be short.
  mangleProps: /^(accessory|bare|column|faceStep|faces|firstPair|follows|haircuts|hairIs|highest|look|looks|lowest|named|pairStep|picture|row|rules|side|sides|variant|variants|weight)$/,
  format: 'esm',
  target: 'es2022',
  write: false,
});
for (const { path: file, text } of outputFiles) {
  // Not with esbuild, which leaves out the PURE marks. Without them, a bundler cannot drop what an app does not use.
  const { code } = await minify(text, {
    module: true,
    ecma: 2022,
    compress: { passes: 3, directives: false },
    format: { preserve_annotations: true },
  });
  writeFileSync(path(`dist/${basename(file)}`), code);
}

// ---------- the types ----------

/** Every declaration in the types that tsc wrote, by its name, with its comment. */
const declarations = new Map();
const read = (name) => readFileSync(path(`build/${name}.d.ts`), 'utf8');
const imports = (text) => [...text.matchAll(/ from '\.\/(.*?)\.js'/g)].map(([, name]) => name);
const seen = new Set(ENTRIES);
for (const module of seen) {
  const text = read(module);
  for (const next of imports(text)) seen.add(next);
  for (const [whole, , kind, name] of text.matchAll(
    /^(\/\*\*(?:(?!\*\/)[^])*\*\/\n)?(?:export )?(declare (?:const|function)|interface|type) (\w+)[^]*?(?=^(?:\/\*\*|export|declare|interface|type|import)\b|^\/\*\*|(?![^]))/gm,
  )) {
    if (declarations.has(name)) throw new Error(`Two modules declare ${name}, so the types cannot go into one file`);
    declarations.set(name, { whole, kind });
  }
}
/** What an entry point exports, also from other modules. */
const exportsOf = (text) => [
  ...[...text.matchAll(/^export (?:declare (?:const|function)|interface|type) (\w+)/gm)].map(([, name]) => name),
  ...[...text.matchAll(/^export (?:type )?\{(.+?)\}/gm)].flatMap(([, names]) => names.split(',').map((name) => name.replace('type', '').trim())),
];
const main = exportsOf(read('index'));
for (const entry of ENTRIES) {
  const names = new Set(exportsOf(read(entry)));
  const own = new Set(names);
  const fromMain = new Set();
  let out = '';
  // The set grows while this goes over it: what a declaration mentions comes along, but is not exported.
  for (const name of names) {
    const { whole } = declarations.get(name);
    out += own.has(name) ? whole : whole.replace(/^export /m, '');
    const code = whole.replace(/\/\*\*[^]*?\*\//g, '');
    for (const [word] of code.matchAll(/\w+/g)) {
      if (!declarations.has(word) || names.has(word)) continue;
      if (entry !== 'index' && main.includes(word)) fromMain.add(word);
      else names.add(word);
    }
  }
  const outside = [...new Set(read(entry).concat(...[...seen].map(read)).match(/^import .* from 'react';$/gm))]
    .flatMap((line) => line.match(/\{(.*)\}/)[1].split(',').map((name) => name.replace('type', '').trim()))
    .filter((name) => new RegExp(`\\b${name}\\b`).test(out));
  const head = [
    outside.length && `import type { ${[...new Set(outside)].join(', ')} } from 'react';\n`,
    fromMain.size && `import type { ${[...fromMain].join(', ')} } from './index.js';\n`,
  ].filter(Boolean);
  writeFileSync(path(`dist/${entry}.d.ts`), head.join('') + out + 'export {};\n');
}
