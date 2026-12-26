/* Shared by the front page and the docs: Peeks that move, coloured code and copy buttons. Loaded after peeks.bundle.js. */
const PeeksKit = (() => {
'use strict';
const { PAIRS, POSES, pairOf, partsOf, peekPixels } = Peeks;
const $ = (id) => document.getElementById(id);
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

/* A Peek plus the edge it looks in from. */
function art(n) {
  const px = new Uint32Array(peekPixels(n).buffer), hair = rgba(PAIRS[pairOf(n)].hair), pose = POSES.indexOf(partsOf(n).pose);
  let from = 'bottom';
  if (pose === 2) from = 'top';
  else if (pose) {
    let l = 0, r = 0;
    for (let y = 0; y < 12; y++) { if (px[y * 12] !== hair) l++; if (px[y * 12 + 11] !== hair) r++; }
    from = l >= r ? 'left' : 'right';
  }
  return { n, px, hair, from };
}

/* Which source pixel shows at x,y when the face sits `off` pixels back behind its edge. */
function sample(a, x, y, off) {
  if (off) {
    if (a.from === 'bottom') y -= off; else if (a.from === 'top') y += off;
    else if (a.from === 'left') x += off; else x -= off;
    if (off > 0) { if (x < 0 || y < 0 || x > 11 || y > 11) return a.hair; }
    else { x = Math.min(11, Math.max(0, x)); y = Math.min(11, Math.max(0, y)); }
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

const backOut = (t) => { const c = 2.1, u = t - 1; return 1 + (c + 1) * u * u * u + c * u * u; };

class View {
  constructor(canvas, onDraw) {
    this.cv = canvas; this.cx = canvas.getContext('2d'); this.im = this.cx.createImageData(12, 12);
    this.out = new Uint32Array(this.im.data.buffer); this.a = null; this.off = 0; this.onDraw = onDraw; this.plan = null;
  }
  paint() {
    if (!this.a) return;
    for (let y = 0, i = 0; y < 12; y++) for (let x = 0; x < 12; x++) this.out[i++] = sample(this.a, x, y, this.off);
    this.cx.putImageData(this.im, 0, 0);
    if (this.onDraw) this.onDraw(this);
  }
  set(n) { this.plan = null; this.a = art(n); this.off = 0; this.paint(); }
  hide(n) { this.plan = null; if (n !== undefined) this.a = art(n); this.off = 12; this.paint(); }
  /* swap now, then rise the last `from` pixels */
  pop(n, from = 5, delay = 0, ms = 0) {
    if (n !== undefined) this.a = art(n);
    if (calm.matches) { this.off = 0; this.plan = null; this.paint(); return; }
    this.off = from; this.paint();
    this.plan = { kind: 'up', from, start: performance.now() + delay, ms: ms || 170 + from * 24 };
    wake(this);
  }
  /* go down behind the edge, then come back up as n (or stay down) */
  duck(n, delay = 0) {
    if (calm.matches) { if (n === null) this.hide(); else this.set(n === undefined ? this.a.n : n); return; }
    this.plan = { kind: 'down', from: this.off, start: performance.now() + delay, ms: 150, next: n === undefined ? this.a.n : n };
    wake(this);
  }
  hop(delay = 0) { if (!this.plan && this.off === 0 && !calm.matches) { this.plan = { kind: 'hop', start: performance.now() + delay, ms: 260 }; wake(this); } }
  step(now) {
    const p = this.plan;
    if (!p) return false;
    const t = (now - p.start) / p.ms;
    if (t < 0) return true;
    let off;
    if (p.kind === 'up') off = t >= 1 ? 0 : Math.round(p.from * (1 - backOut(t)));
    else if (p.kind === 'hop') off = t >= 1 ? 0 : t < 0.5 ? -1 : 0;
    else off = t >= 1 ? 12 : Math.round(p.from + (12 - p.from) * t * t);
    if (off !== this.off) { this.off = off; this.paint(); }
    if (t < 1) return true;
    this.plan = null;
    if (p.kind === 'down' && p.next !== null) { this.pop(p.next, 12); return !!this.plan; }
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

/* ---------- code ---------- */

function paintCode(el, text) {
  el.textContent = '';
  const re = /(\/\/[^\n]*|# [^\n]*)|("(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*')|\b(use|let|import|from|const|await|lambda|export|assert|for|in)\b|(\b\d+\b)/g;
  let at = 0, m;
  while ((m = re.exec(text))) {
    el.append(text.slice(at, m.index));
    const s = document.createElement('span'); s.className = m[1] ? 'c' : m[2] ? 's' : m[3] ? 'k' : 'd'; s.textContent = m[0];
    el.append(s); at = re.lastIndex;
  }
  el.append(text.slice(at));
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
return { View, calm, copy, moving, onSeen, paintCode, rgba, sample, tile, wake };
})();
