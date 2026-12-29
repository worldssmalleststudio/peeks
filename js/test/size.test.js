import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { gzipSync } from 'node:zlib';
import { buildSync } from 'esbuild';

/** Bundles a few lines of an app as a bundler would for the web. Gives what is loaded at once, and what waits. */
function bundle(code) {
  const { outputFiles, metafile } = buildSync({
    stdin: { contents: code, resolveDir: fileURLToPath(new URL('.', import.meta.url)) },
    external: ['react'],
    bundle: true,
    splitting: true,
    minify: true,
    format: 'esm',
    target: 'es2022',
    outdir: 'out',
    write: false,
    metafile: true,
  });
  const files = new Map(Object.keys(metafile.outputs).map((path, i) => [path, outputFiles[i]]));
  const now = new Set();
  const load = (path) => {
    if (now.has(path)) return;
    now.add(path);
    for (const i of metafile.outputs[path].imports) if (i.kind === 'import-statement' && !i.external) load(i.path);
  };
  load(Object.keys(metafile.outputs).find((path) => metafile.outputs[path].entryPoint === '<stdin>'));
  const has = (paths, name) =>
    paths.some((path) => metafile.outputs[path].inputs[Object.keys(metafile.inputs).find((i) => i.endsWith(name))]);
  const later = [...files.keys()].filter((path) => !now.has(path));
  const sizeOf = (paths) => paths.reduce((sum, path) => sum + gzipSync(files.get(path).contents, { level: 9 }).length, 0);
  return {
    size: sizeOf([...now]),
    sizeLater: sizeOf(later),
    motion: has([...now], '/motion.js'),
    motionLater: has(later, '/motion.js'),
  };
}

// Bytes after minifying and gzip, with a little room. If new drawings need more, raise the limit in the same change.
const LIMITS = [
  ['a number', 1900, `import { peekNumber } from '@worldssmalleststudio/peeks'; console.log(peekNumber('a'))`],
  ['a number and its SVG', 10650, `import { peekNumber, peekSvg } from '@worldssmalleststudio/peeks'; console.log(peekSvg(peekNumber('a')))`],
  ['pixels', 9650, `import { peekPixels } from '@worldssmalleststudio/peeks'; console.log(peekPixels(1))`],
  ['React', 11850, `import { Peek } from '@worldssmalleststudio/peeks/react'; console.log(Peek)`],
  ['motion', 10450, `import { movePeek } from '@worldssmalleststudio/peeks/motion'; console.log(movePeek)`],
  ['everything in the main entry', 13550, `import * as all from '@worldssmalleststudio/peeks'; console.log(all)`],
];
for (const [name, limit, code] of LIMITS) {
  test(`${name} fits in ${limit} bytes`, (t) => {
    const { size, sizeLater, motion, motionLater } = bundle(code);
    t.diagnostic(`${size} bytes${sizeLater ? `, and ${sizeLater} when it is used` : ''}`);
    assert.ok(size <= limit, `${size} bytes`);
    assert.ok(sizeLater <= 1600, `${sizeLater} bytes when it is used`);
    assert.equal(motion, name === 'motion', 'motion is only there when it is imported');
    assert.equal(motionLater, name === 'React', 'React loads it when it is used');
  });
}
