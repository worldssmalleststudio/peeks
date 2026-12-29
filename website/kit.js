/* Shared by the front page and the docs: Peeks that move, coloured code and copy buttons. Loaded after peeks.bundle.js. */
const PeeksKit = (() => {
'use strict';
const { DUCK_MS, HIDDEN, HOP_MS, PAIRS, SLIDE_MS, SLIDE_MS_PER_PIXEL, SLIDE_OVERSHOOT, pairOf, peekEdge, peekPixels } = Peeks;
const $ = (id) => document.getElementById(id);
/* 1,231,008,576. The first toLocaleString starts up all of Intl, which is a long wait for a few commas. */
const fmt = (n) => String(n).replace(/\B(?=(\d{3})+$)/g, ',');
const calm = matchMedia('(prefers-reduced-motion: reduce)');

/* ---------- Peeks that move ---------- */

const rgbCache = new Map();
const LITTLE = new Uint8Array(new Uint32Array([1]).buffer)[0] === 1;
function rgba(hex) {
  let v = rgbCache.get(hex);
  if (v === undefined) {
    const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));
    v = LITTLE ? (255 << 24 | b << 16 | g << 8 | r) >>> 0 : (r << 24 | g << 16 | b << 8 | 255) >>> 0;
    rgbCache.set(hex, v);
  }
  return v;
}

/* Pack 12x12 RGBA bytes into a destination Uint32Array with zero intermediate typed-array allocations. */
function packPixels(n, dst, offset = 0) {
  const raw = peekPixels(n);
  if (LITTLE) {
    for (let p = 0, q = 0; p < 144; p++, q += 4) dst[offset + p] = (0xFF000000 | (raw[q + 2] << 16) | (raw[q + 1] << 8) | raw[q]) >>> 0;
  } else {
    for (let p = 0, q = 0; p < 144; p++, q += 4) dst[offset + p] = ((raw[q] << 24) | (raw[q + 1] << 16) | (raw[q + 2] << 8) | 0xFF) >>> 0;
  }
}

/* Bounded cache of decoded 12x12 Peek sprites + entry edge so repeated Peeks skip peekPixels/peekEdge. */
const artCache = new Map();
function art(n) {
  let entry = artCache.get(n);
  if (entry) return entry;
  const px = new Uint32Array(144);
  packPixels(n, px, 0);
  entry = { n, px, hair: rgba(PAIRS[pairOf(n)].hair), from: peekEdge(n) };
  if (artCache.size >= 256) artCache.delete(artCache.keys().next().value);
  artCache.set(n, entry);
  return entry;
}

/* Which source pixel shows at x,y when the face sits `off` pixels back behind its edge. */
function sample(a, x, y, off) {
  if (off) {
    if (a.from === 'bottom') y -= off; else if (a.from === 'top') y += off;
    else if (a.from === 'left') x += off; else x -= off;
    if (off > 0) { if (x < 0 || y < 0 || x > 11 || y > 11) return a.hair; }
    else { if (x < 0) x = 0; else if (x > 11) x = 11; if (y < 0) y = 0; else if (y > 11) y = 11; }
  }
  return a.px[y * 12 + x];
}

/* One animation frame loop for the whole page. It stops as soon as nothing is moving. */
const moving = new Set();
let ticking = false;
function tick(now) {
  for (const v of moving) if (!v.step(now)) moving.delete(v);
  if (moving.size) requestAnimationFrame(tick); else ticking = false;
}
function wake(v) { moving.add(v); if (!ticking) { ticking = true; requestAnimationFrame(tick); } }

/* the same timing as @worldssmalleststudio/peeks/motion */
const backOut = (t) => { const c = SLIDE_OVERSHOOT, u = t - 1; return 1 + (c + 1) * u * u * u + c * u * u; };

class View {
  constructor(canvas, onDraw) {
    this.cv = canvas; this.cx = null; this.im = null; this.out = null;
    this.n = undefined; this.a = null; this.off = 0; this.onDraw = onDraw; this.plan = null;
  }
  ensure() {
    if (!this.cx) {
      this.cx = this.cv.getContext('2d', { alpha: false });
      this.im = this.cx.createImageData(12, 12);
      this.out = new Uint32Array(this.im.data.buffer);
    }
    if (!this.a && this.n !== undefined) this.a = art(this.n);
  }
  paint() {
    this.ensure();
    if (!this.a) return;
    if (this.off === 0) this.out.set(this.a.px);
    else if (this.off >= HIDDEN) this.out.fill(this.a.hair);
    else {
      for (let y = 0, i = 0; y < 12; y++) for (let x = 0; x < 12; x++) this.out[i++] = sample(this.a, x, y, this.off);
    }
    this.cx.putImageData(this.im, 0, 0);
    if (this.onDraw) this.onDraw(this);
  }
  set(n) {
    this.plan = null;
    if (n !== undefined) { this.n = n; this.a = art(n); }
    this.off = 0;
    this.paint();
  }
  /* When offscreen and never painted yet, solid hair CSS background avoids 2D context + GPU backing allocation. */
  hide(n) {
    this.plan = null;
    if (n !== undefined) { this.n = n; this.a = null; }
    this.off = HIDDEN;
    if (!this.cx && !this.onDraw && this.n !== undefined) {
      this.cv.style.backgroundColor = PAIRS[pairOf(this.n)].hair;
      return;
    }
    if (this.n !== undefined) this.a = art(this.n);
    this.paint();
  }
  /* swap now, then rise the last `from` pixels */
  pop(n, from = 5, delay = 0, ms = 0) {
    if (n !== undefined) { this.n = n; this.a = art(n); }
    else if (!this.a && this.n !== undefined) this.a = art(this.n);
    if (calm.matches) { this.off = 0; this.plan = null; this.paint(); return; }
    this.off = from; this.paint();
    this.plan = { kind: 'up', from, start: performance.now() + delay, ms: ms || SLIDE_MS + from * SLIDE_MS_PER_PIXEL };
    wake(this);
  }
  /* go down behind the edge, then come back up as n (or stay down) */
  duck(n, delay = 0) {
    const target = n === undefined ? this.n : n;
    if (calm.matches) { if (n === null) this.hide(); else this.set(target); return; }
    this.plan = { kind: 'down', from: this.off, start: performance.now() + delay, ms: DUCK_MS, next: target };
    wake(this);
  }
  hop(delay = 0) { if (!this.plan && this.off === 0 && !calm.matches) { this.plan = { kind: 'hop', start: performance.now() + delay, ms: HOP_MS }; wake(this); } }
  step(now) {
    const p = this.plan;
    if (!p) return false;
    const t = (now - p.start) / p.ms;
    if (t < 0) return true;
    let off;
    if (p.kind === 'up') off = t >= 1 ? 0 : Math.round(p.from * (1 - backOut(t)));
    else if (p.kind === 'hop') off = t >= 1 ? 0 : t < 0.5 ? -1 : 0;
    else off = t >= 1 ? HIDDEN : Math.round(p.from + (HIDDEN - p.from) * t * t);
    if (off !== this.off) { this.off = off; this.paint(); }
    if (t < 1) return true;
    this.plan = null;
    if (p.kind === 'down' && p.next !== null) { this.pop(p.next, HIDDEN); return !!this.plan; }
    return false;
  }
}

function tile(cls = '') {
  const c = document.createElement('canvas');
  c.width = c.height = 12; c.className = ('px ' + cls).trim();
  return c;
}

/* Run once when an element first comes on screen. */
function onSeen(el, fn, margin = '0px') {
  const io = new IntersectionObserver((es) => { if (es.some((e) => e.isIntersecting)) { io.disconnect(); fn(); } }, { rootMargin: margin });
  io.observe(el);
}

/* ---------- installing ---------- */

const INSTALL = { cargo: 'cargo add peeks', npm: 'npm install @worldssmalleststudio/peeks', pip: 'pip install peeks' };
/* The same page without installing. The two READMEs for the web have it too, and js/test/docs.test.js compares them. */
const VERSION = '0.1.0'; /* the newest one on npm */
const CDN = `<div id="face"></div>
<script type="module">
  import { peekNumber, peekSvg } from 'https://cdn.jsdelivr.net/npm/@worldssmalleststudio/peeks@${VERSION}/+esm';
  document.getElementById('face').innerHTML = peekSvg(peekNumber('mia@example.com'), { size: 96 });
</script>`;

/* ---------- code ---------- */

/* A word right after a colon, as in Peek::from, is no keyword: the colon is matched with it, and it stays plain. Not with a
   lookbehind: Safari before 16.4 cannot read one, and then nothing in this file runs. */
const CODE_RE = /(\/\/[^\n]*|# [^\n]*)|("(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*')|(:?\b(?:use|let|import|from|const|await|lambda|export|assert|for|in|fn|def|function|return|if|else|as)\b)|(\b\d+\b)/g;
function paintCode(el, text) {
  try { el.replaceChildren(coloured(text)); } catch { el.textContent = text; }
}
function coloured(text) {
  const frag = document.createDocumentFragment();
  CODE_RE.lastIndex = 0;
  let at = 0, m;
  while ((m = CODE_RE.exec(text))) {
    if (m[3] && m[3][0] === ':') continue;
    if (m.index > at) frag.append(text.slice(at, m.index));
    const s = document.createElement('span'); s.className = m[1] ? 'c' : m[2] ? 's' : m[3] ? 'k' : 'd'; s.textContent = m[0];
    frag.append(s); at = CODE_RE.lastIndex;
  }
  if (at < text.length) frag.append(text.slice(at));
  return frag;
}
async function copy(btn, text) {
  let ok = true;
  try { await navigator.clipboard.writeText(text); } catch {
    const a = document.createElement('textarea'); a.value = text; a.className = 'sr'; document.body.append(a); a.select();
    ok = document.execCommand('copy'); a.remove(); btn.focus();
  }
  const use = btn.querySelector('use'), label = btn.querySelector('span');
  btn.dataset.label ||= label.textContent; btn.dataset.icon ||= use.getAttribute('href');
  label.textContent = ok ? 'Copied' : 'Could not copy'; if (ok) use.setAttribute('href', '#i-check');
  $('toast').textContent = label.textContent;
  if (ok && !calm.matches) btn.querySelector('svg').animate([{ transform: 'scale(0.4)' }, { transform: 'scale(1)' }], { duration: 240, easing: 'cubic-bezier(0.34, 1.7, 0.64, 1)' });
  clearTimeout(btn._t);
  btn._t = setTimeout(() => { label.textContent = btn.dataset.label; use.setAttribute('href', btn.dataset.icon); $('toast').textContent = ''; }, 1400);
}

/* ---------- the star button ---------- */

/* How many stars, asked once an hour after the page has loaded. Under 10, or with no answer, the button has no number. */
const STARS_KEY = 'peeks-stars', STARS_FROM = 10, HOUR = 3600e3;
function showStars(n) {
  if (n < STARS_FROM) return;
  for (const a of document.querySelectorAll('.star')) {
    const tag = a.querySelector('.star-n');
    tag.textContent = fmt(n); tag.hidden = false;
    a.setAttribute('aria-label', `Star Peeks on GitHub, ${fmt(n)} stars`);
  }
}
function keptStars() {
  try {
    const { n, at } = JSON.parse(localStorage.getItem(STARS_KEY)), age = Date.now() - at;
    return Number.isInteger(n) && age >= 0 && age < HOUR ? n : null;
  } catch { return null; }
}
async function askStars() {
  try {
    const res = await fetch('https://api.github.com/repos/worldssmalleststudio/peeks');
    if (!res.ok) return;
    const n = (await res.json()).stargazers_count;
    if (!Number.isInteger(n)) return;
    showStars(n);
    localStorage.setItem(STARS_KEY, JSON.stringify({ n, at: Date.now() }));
  } catch { /* offline, blocked or no storage: the button is fine without a number */ }
}
try {
  const kept = keptStars();
  if (kept !== null) showStars(kept);
  else if (document.readyState === 'complete') askStars();
  else addEventListener('load', askStars, { once: true });
} catch { /* the Peeks do not wait for a number */ }
/* Safari on an iPhone shows :active looks only on a page that listens for touches. */
document.addEventListener('touchstart', () => {}, { passive: true });
/* From design/settle.mjs, and js/test/docs.test.js checks them: how many faces there are, how many ids that count up are all different, and the chance that two people get the same Peek. */
const FACES = 3371520, IDS = 48160000, MATCH = 7.06e-9;
return { CDN, FACES, IDS, MATCH, INSTALL, View, backOut, calm, copy, fmt, moving, onSeen, packPixels, paintCode, rgba, sample, tile, wake };
})();
