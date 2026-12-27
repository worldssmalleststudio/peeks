// Builds demo/dist/index.html: one file with everything inside, so it opens with a double click
// and can be hosted anywhere. Run with `npm run demo` in js/.
import { createHash } from 'node:crypto';
import { createRequire } from 'node:module';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const here = (path) => fileURLToPath(new URL(path, import.meta.url));
const { buildSync } = createRequire(new URL('../js/package.json', import.meta.url))('esbuild');

const script = buildSync({
  entryPoints: [here('main.js')],
  alias: { '@worldssmalleststudio/peeks': here('../js/dist/index.js') },
  bundle: true,
  minify: true,
  format: 'iife',
  target: 'es2022',
  write: false,
}).outputFiles[0].text.trim();

// The browser itself blocks every request, so nothing typed can leave the page.
const hash = createHash('sha256').update(script).digest('base64');
const csp = `default-src 'none'; script-src 'sha256-${hash}'; style-src 'unsafe-inline'; img-src data:; base-uri 'none'; form-action 'none'`;

const page = readFileSync(here('index.html'), 'utf8')
  .replace('<!-- CSP -->', () => `<meta http-equiv="Content-Security-Policy" content="${csp}">`)
  .replace('<!-- SCRIPT -->', () => `<script>${script}</script>`);
mkdirSync(here('dist'), { recursive: true });
writeFileSync(here('dist/index.html'), page);
console.log(`demo/dist/index.html, ${(page.length / 1024).toFixed(1)} KB. Open it in a browser.`);
