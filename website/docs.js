/* Peeks docs. Every face, number and chance here comes from the real package in peeks.bundle.js. */
(() => {
'use strict';
const { DUCK_MS, HIDDEN, HOP_MS, PAIRS, PEEK_COUNT, SLIDE_MS, SLIDE_MS_PER_PIXEL, RANKS, POSES, WEAR, HEADS, EYES, NEWEST_SET, movePeek, nextFree, pairOf, partsOf, peekEdge, peekFrame, peekMotion, peekMovingSvg, peekNumber, peekNumberFromId, peekPixels, rankOf, starsOf, wears, withPair } = Peeks;
const { CDN, INSTALL, View, calm, copy, fmt, moving, onSeen, paintCode, tile } = PeeksKit;
const hasRIC = typeof requestIdleCallback === 'function';
const $ = (id) => document.getElementById(id), all = (q, el = document) => [...el.querySelectorAll(q)];
const make = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text !== undefined) e.textContent = text; return e; };
const LIGHT = PAIRS.filter((p) => !p.dark).length;
/* how many ids that count up are all different, in whole blocks of 10,000 */
const ROOM = Math.floor(Math.min(...RANKS.map((r) => r.room / r.chance)) / 10) * 10000;
const WHO = 'mia@example.com', MIA = peekNumber(WHO);

/* ---------- small Peeks ---------- */

/* They wait behind their edge and look in the first time you see them, in a wave from the top left. */
const views = new Map(), GROUPS = '.faces, .pairs, .few, .picked, .shown';
const rise = new IntersectionObserver((es) => {
  const groups = new Map();
  for (const e of es) if (e.isIntersecting) {
    rise.unobserve(e.target);
    const g = e.target.closest(GROUPS); if (!groups.has(g)) groups.set(g, []); groups.get(g).push(e);
  }
  for (const [g, list] of groups) {
    const left = Math.min(...list.map((e) => e.boundingClientRect.left)), top = Math.min(...list.map((e) => e.boundingClientRect.top));
    /* `next_free` walks from one to the next, so its row takes its time */
    const at = list.map((e) => ((e.boundingClientRect.left - left) * 0.55 + (e.boundingClientRect.top - top) * 0.7) * (g.id === 'walk' ? 2.6 : 1));
    const squeeze = Math.min(1, (g.id === 'walk' ? 1100 : 520) / Math.max(...at, 1));
    list.forEach((e, i) => views.get(e.target).pop(undefined, 12, at[i] * squeeze));
  }
}, { rootMargin: '0px 0px -8% 0px' });
function seat(c, n) {
  const v = new View(c); views.set(c, v);
  if (calm.matches) v.set(n); else { v.hide(n); rise.observe(c); }
  return v;
}
function peek(n) { const c = tile(); c.setAttribute('aria-hidden', 'true'); seat(c, n); return c; }
/* on paper everybody is in */
addEventListener('beforeprint', () => {
  ensureTried(true);
  ensureWalk();
  ensureMotion();
  ensureRankScan(true);
  blocks.forEach((b) => { if (b.dirty) b.show(); });
  views.forEach((v) => { if (v.n !== undefined) v.set(v.n); });
});

/* Point at one and it hops, together with every other one in the row that is the same Peek. Poke it and it ducks and comes back. */
function face(n, label, cls, next) {
  const f = make('figure', cls), c = peek(n), v = views.get(c); f.append(c); if (label !== undefined) f.append(make('figcaption', '', label));
  f.addEventListener('pointerenter', () => { v.hop(); let k = 0; for (const o of all('canvas', f.parentNode)) if (o !== c && views.get(o).n === v.n) views.get(o).hop(++k * 45); });
  c.addEventListener('click', () => v.duck(next && next()));
  return f;
}

const logo = new View($('logo')); logo.set(MIA);
$('logo').parentNode.addEventListener('pointerenter', () => logo.hop());
const scheduleIdle = (fn, ms = 120) => (hasRIC ? requestIdleCallback(fn, { timeout: ms }) : setTimeout(fn, 0));
const scheduleSlice = (fn) => requestAnimationFrame(fn);
scheduleIdle(() => {
  const c = make('canvas'); c.width = c.height = 48; c.getContext('2d').putImageData(new ImageData(peekPixels(MIA, 48), 48), 0, 0); $('favicon').href = c.toDataURL();
}, 400);
const NUMBERS = { room: fmt(ROOM), count: fmt(PEEK_COUNT), faces: fmt(PEEK_COUNT / PAIRS.length), pairs: PAIRS.length, dark: PAIRS.length - LIGHT };
all('[data-n]').forEach((e) => { e.textContent = NUMBERS[e.dataset.n]; });
all('[data-ids]').forEach((e) => {
  const frag = document.createDocumentFragment();
  e.dataset.ids.split(' ').forEach((id) => frag.append(face(peekNumberFromId(+id), e.dataset.label ? 'Id ' + id : 'User ' + id)));
  e.append(frag);
});

/* ---------- names and emails ---------- */

{
  const frag = document.createDocumentFragment();
  [WHO, ' MIA@Example.com ', 'mia', 'mia2@example.com'].forEach((t) => frag.append(face(peekNumber(t), `"${t}"`)));
  $('same-text').append(frag);
}
let triedStarted = false;
function ensureTried(sync = false) {
  if (triedStarted) return;
  triedStarted = true;
  const seen = new Set(), tried = 10000;
  let i = 1;
  const finish = () => {
    $('tried').textContent = `Your browser just tried ${fmt(tried)} made-up emails. ${fmt(tried - seen.size)} of them got a Peek that was already taken.`;
  };
  if (sync) {
    for (; i <= tried; i++) seen.add(peekNumber(`user${i}@example.com`));
    finish();
    return;
  }
  const chunk = () => {
    const stop = performance.now() + 6;
    while (i <= tried) {
      seen.add(peekNumber(`user${i}@example.com`));
      i++;
      if ((i & 63) === 0 && performance.now() >= stop) break;
    }
    if (i <= tried) scheduleSlice(chunk);
    else finish();
  };
  scheduleSlice(chunk);
}
{
  /* the chance that two people match, taking every Peek of a rank as equally likely */
  const two = RANKS.reduce((sum, r) => sum + (r.chance / 1000) ** 2 / r.room, 0);
  const rough = (x) => { const u = 10 ** Math.floor(Math.log10(x)); return Math.round(x / u) * u; };
  const frag = document.createDocumentFragment();
  for (const n of [100, 1000, 10000, 100000]) {
    const pairs = n * (n - 1) / 2 * two, any = 1 - Math.exp(-pairs), tr = make('tr');
    tr.append(make('td', '', fmt(n)), make('td', '', any < 0.01 ? 'Under 1%' : any > 0.99 ? 'Practically certain' : `About ${Math.round(any * 10) * 10}%`), make('td', '', pairs < 1 ? 'Under 1' : 'About ' + fmt(rough(pairs))));
    frag.append(tr);
  }
  $('odds').append(frag);
  onSeen($('of'), () => ensureTried(false), '600px 0px');
}
let walkStarted = false;
function ensureWalk() {
  if (walkStarted) return;
  walkStarted = true;
  (async () => {
    const taken = new Set([MIA]);
    const frag = document.createDocumentFragment();
    frag.append(face(MIA, 'Taken', 'first'));
    for (let i = 0; i < 5; i++) { const n = await nextFree(MIA, (x) => taken.has(x)); taken.add(n); frag.append(face(n, ['1st', '2nd', '3rd', '4th', '5th'][i])); }
    $('walk').append(frag);
  })();
}
onSeen($('next-free'), ensureWalk, '450px 0px');
{
  const frag = document.createDocumentFragment();
  [12, 24, 48, 96, 120].forEach((s) => { const f = face(MIA, String(s)); f.firstChild.style.width = f.firstChild.style.height = s + 'px'; frag.append(f); });
  $('sizes').append(frag);
}

/* ---------- motion ---------- */

/* Straight from @worldssmalleststudio/peeks/motion. The big one draws its own frames, so the slider can show the offset of each. */
const mo = { n: MIA, at: 0, cx: null, run: null, plays: 0 };
const EDGES = [WHO, 'mia', 'vik', 'pia'].map((s) => peekNumber(s));
function frameSay() { $('mo-say').textContent = lang === 'cargo' || lang === 'pip' ? `peek.frame(${mo.at})` : `peekFrame(${mo.n}, ${mo.at})`; }
function showFrame(n, at) {
  mo.n = n; mo.at = at;
  mo.cx.putImageData(new ImageData(peekFrame(n, at), 12), 0, 0);
  $('mo-at').value = at; $('mo-at').setAttribute('aria-valuetext', `${at} pixels behind its edge`);
  frameSay();
}
function ensureMotion() {
  if (mo.run) return;
  mo.cx = $('mo').getContext('2d', { alpha: false });
  mo.run = peekMotion(mo.n, showFrame);
  showFrame(mo.n, calm.matches ? 0 : HIDDEN);
}
/* after a drag, go on from where it was let go */
const caughtUp = () => { if (mo.at) mo.run.slideIn(mo.n, mo.at); };
const slideIn = () => mo.run.slideIn(mo.n, HIDDEN);
const duckAs = (n) => { caughtUp(); mo.run.change(n); };
$('mo-in').addEventListener('click', slideIn);
$('mo-hop').addEventListener('click', () => { if (mo.at) caughtUp(); else mo.run.hop(); });
$('mo-duck').addEventListener('click', () => duckAs(mo.n));
$('mo').addEventListener('click', () => duckAs(mo.n));
$('mo').addEventListener('pointerenter', () => { if (!mo.at) mo.run.hop(); });
$('mo-at').addEventListener('input', (e) => { const at = +e.target.value; mo.run.stop(); showFrame(mo.n, at); });
const edgeButtons = EDGES.map((n) => {
  const b = make('button'), c = tile(); b.type = 'button'; b.setAttribute('aria-pressed', n === mo.n);
  c.style.backgroundColor = PAIRS[pairOf(n)].hair; c.setAttribute('aria-hidden', 'true');
  b.append(c, make('span', '', peekEdge(n)));
  b.addEventListener('click', () => { edgeButtons.forEach((o) => o.setAttribute('aria-pressed', o === b)); duckAs(n); });
  $('mo-edges').append(b); return b;
});
function playSvg() { $('mo-svg').src = `data:image/svg+xml,${encodeURIComponent(peekMovingSvg(EDGES[1], { size: 96 }))}#${++mo.plays}`; }
$('mo-again').addEventListener('click', playSvg);
const sayCalm = () => { $('mo-calm').hidden = !calm.matches; };
sayCalm(); calm.addEventListener('change', sayCalm);
$('timing').tBodies[0].append(...[
  ['Slide in', `${SLIDE_MS + SLIDE_MS_PER_PIXEL * HIDDEN} ms`, `${HIDDEN} to 0, a little past it and back`],
  ['Hop', `${HOP_MS} ms`, '-1 for the first half, then 0'],
  ['Duck', `${DUCK_MS} ms`, `0 to ${HIDDEN}, faster and faster`],
].map((row) => { const tr = make('tr'); tr.append(...row.map((t) => make('td', '', t))); return tr; }));
onSeen($('motion'), ensureMotion, '600px 0px');
onSeen($('bench'), () => { ensureMotion(); slideIn(); edgeButtons.forEach((b, i) => setTimeout(() => movePeek(b.firstChild, EDGES[i]), calm.matches ? 0 : 120 + i * 60)); }, '-20% 0px');
onSeen($('mo-svg'), playSvg, '-10% 0px');

/* ---------- colour pairs ---------- */

const swatches = (() => {
  const frag = document.createDocumentFragment();
  const list = PAIRS.map((p, i) => {
    const b = make('button'); b.type = 'button'; b.setAttribute('aria-label', `Pair ${i}, hair ${p.hair}, face ${p.face}`);
    b.append(peek(withPair(MIA, i)), make('span', '', i));
    b.addEventListener('pointerenter', () => views.get(b.firstChild).hop());
    b.addEventListener('click', () => { pick(i); views.get(b.firstChild).hop(); });
    frag.append(b);
    return b;
  });
  $('pair-grid').append(frag);
  return list;
})();
let picked = pairOf(MIA);
const big = seat($('picked').querySelector('canvas'), MIA);
$('picked').addEventListener('pointerenter', () => big.hop());
big.cv.addEventListener('click', () => big.duck());
function pick(i) {
  if (i !== picked) big.pop(withPair(MIA, i), 5);
  picked = i;
  swatches.forEach((b, k) => b.setAttribute('aria-pressed', k === i));
  all('dd', $('picked')).forEach((d, k) => { d.textContent = [i + (PAIRS[i].dark ? ' (dark)' : ''), PAIRS[i].hair, PAIRS[i].face][k]; });
  blocks.filter((b) => b.key === 'pair').forEach((b) => { if (b.near) b.show(); else b.dirty = true; });
}

/* ---------- ranks ---------- */

const rankFew = RANKS.map(() => []), rankLeast = RANKS.map(() => Infinity), rankWorn = new Map();
const rankBoxes = [], rankStarCells = [];
/* somebody else from the list who is not on screen */
const otherFrom = (list, row) => { const here = new Set(row.map((c) => views.get(c).n)), free = list.filter((n) => !here.has(n)); return free[Math.floor(Math.random() * free.length)]; };
{
  const tbody = $('rank-table').tBodies[0], frag = document.createDocumentFragment();
  const defaultStars = ['0', '1', '2', '3 to 4', '5 or more'];
  RANKS.forEach((r, i) => {
    const tr = make('tr'), eg = make('td'), box = make('div', 'few');
    eg.append(box); rankBoxes.push(box);
    tr.addEventListener('pointerenter', () => all('canvas', box).forEach((c, k) => views.get(c).hop(k * 45)));
    const chance = make('td', '', `${(r.chance / 10).toFixed(1)}% `); chance.append(make('span', 'dim', `1 in ${fmt(+(1000 / r.chance).toPrecision(2))}`));
    const starsTd = make('td', '', defaultStars[i] || ''); rankStarCells.push(starsTd);
    tr.append(make('td', '', r.name), eg, chance, starsTd, make('td', '', fmt(r.room)));
    frag.append(tr);
  });
  tbody.append(frag);

  const rollsFrag = document.createDocumentFragment();
  for (const [title, list] of [['Way in', POSES], ['Wearing', WEAR], ['Head', HEADS], ['Eyes', EYES]]) {
    const d = make('div'), t = make('table', 'grid'), h = make('thead'), hr = make('tr'), b = make('tbody');
    hr.append(make('th', '', title)); for (const x of ['Chance', 'Stars']) { const th = make('th', '', x); th.style.textAlign = 'right'; th.style.paddingRight = x === 'Stars' ? 0 : '12px'; hr.append(th); } h.append(hr);
    for (const p of list.filter((p) => p.chance)) { const tr = make('tr'); tr.append(make('td', '', p.name), make('td', '', p.chance / 10 + '%'), make('td', '', p.stars ? '+' + p.stars : '0')); b.append(tr); }
    t.append(h, b); d.append(t); rollsFrag.append(d);
  }
  $('rolls').append(rollsFrag);
}

let rankScanStarted = false, rankScanId = 0, rankRowsFilled = [false, false, false, false, false], wearFilled = false;
function fillRankRow(i) {
  if (rankRowsFilled[i] || rankFew[i].length < 4) return;
  rankRowsFilled[i] = true;
  const box = rankBoxes[i], frag = document.createDocumentFragment();
  rankFew[i].slice(0, 4).forEach((n) => {
    const c = peek(n);
    c.addEventListener('click', () => views.get(c).duck(otherFrom(rankFew[i], all('canvas', box))));
    frag.append(c);
  });
  box.append(frag);
}
function finishRankScan() {
  for (let i = 0; i < RANKS.length; i++) {
    fillRankRow(i);
    const top = rankLeast[i + 1] - 1;
    rankStarCells[i].textContent = i === RANKS.length - 1 ? `${rankLeast[i]} or more` : top > rankLeast[i] ? `${rankLeast[i]} to ${top}` : rankLeast[i];
  }
  if (!wearFilled) {
    wearFilled = true;
    const frag = document.createDocumentFragment();
    [...rankWorn].sort((a, b) => (a[0] < b[0] ? -1 : 1)).forEach(([w, list]) => {
      const f = face(list[0], w, undefined, () => otherFrom(list, [f.firstChild]));
      frag.append(f);
    });
    $('wear').append(frag);
  }
}
function ensureRankScan(sync = false) {
  if (rankScanId >= 10000) return;
  if (sync) {
    rankScanStarted = true;
    for (; rankScanId < 10000; rankScanId++) {
      const n = peekNumberFromId(rankScanId), r = rankOf(n);
      if (rankFew[r].length < 24) rankFew[r].push(n);
      const st = starsOf(n); if (st < rankLeast[r]) rankLeast[r] = st;
      const w = wears(n);
      if (w && partsOf(n).pose === POSES[0]) { if (!rankWorn.has(w)) rankWorn.set(w, []); rankWorn.get(w).push(n); }
    }
    finishRankScan();
    return;
  }
  if (rankScanStarted) return;
  rankScanStarted = true;
  const step = () => {
    const stop = performance.now() + 6;
    while (rankScanId < 10000) {
      const n = peekNumberFromId(rankScanId++), r = rankOf(n);
      if (rankFew[r].length < 24) {
        rankFew[r].push(n);
        if (rankFew[r].length === 4) fillRankRow(r);
      }
      const st = starsOf(n); if (st < rankLeast[r]) rankLeast[r] = st;
      const w = wears(n);
      if (w && partsOf(n).pose === POSES[0]) { if (!rankWorn.has(w)) rankWorn.set(w, []); rankWorn.get(w).push(n); }
      if ((rankScanId & 63) === 0 && performance.now() >= stop) break;
    }
    if (rankScanId < 10000) scheduleSlice(step);
    else finishRankScan();
  };
  scheduleSlice(step);
}
onSeen($('ranks'), () => ensureRankScan(false), '900px 0px');

/* on a phone each table row is a small list, so every cell carries its heading */
all('.scroll table').forEach((t) => { const heads = all('th', t).map((h) => h.textContent); all('tbody tr', t).forEach((r) => [...r.cells].forEach((c, i) => { c.dataset.th = heads[i]; })); });

/* ---------- code ---------- */

const LANGS = { cargo: 'cargo', npm: 'npm', react: 'React', pip: 'pip', html: 'HTML' };
const SAY = {
  from_id: { cargo: 'Peek::from_id', npm: 'peekNumberFromId', pip: 'Peek.from_id' },
  of: { cargo: 'Peek::of', npm: 'peekNumber', pip: 'Peek.of' },
  next_free: { cargo: 'next_free', npm: 'nextFree', pip: 'next_free' },
};
const CODE = {
  cdn: { html: ['', () => CDN] },
  quick: {
    cargo: ['cargo', () => `use peeks::{Peek, Svg};

let peek = Peek::from_id(42);
let svg = peek.svg(Svg { size: Some(48), title: None });`],
    npm: ['npm', () => `import {
  peekNumberFromId, peekSvg,
} from '@worldssmalleststudio/peeks';

const svg = peekSvg(peekNumberFromId(42), { size: 48 });`],
    react: ['npm', () => `import { peekNumberFromId } from '@worldssmalleststudio/peeks';
import { Peek } from '@worldssmalleststudio/peeks/react';

export const Avatar = ({ user }) => (
  <Peek number={peekNumberFromId(user.id)} />
);`],
    pip: ['pip', () => `# Python 3.11 or later
from peeks import Peek

svg = Peek.from_id(42).svg(size=48)`],
    shows: () => [peekNumberFromId(42), 'User 42, every time.'],
  },
  id: {
    cargo: [, () => `use peeks::Peek;

let peek = Peek::from_id(7);
assert_eq!(peek.number(), ${peekNumberFromId(7)});

// The same id always gives the same Peek.
assert_eq!(Peek::from_id(7), peek);`],
    npm: [, () => `import { peekNumberFromId } from '@worldssmalleststudio/peeks';

const number = peekNumberFromId(7); // ${peekNumberFromId(7)}`],
    pip: [, () => `from peeks import Peek

peek = Peek.from_id(7)
peek.number  # ${peekNumberFromId(7)}`],
  },
  of: {
    cargo: [, () => `use peeks::{Peek, Svg};

let peek = Peek::of("${WHO}");
assert_eq!(peek.number(), ${MIA});
let svg = peek.svg(Svg { size: Some(48), title: Some("Mia") });

// The number is what to save.
let again = Peek::from_number(${MIA}).unwrap();
assert_eq!(again, peek);`],
    npm: [, () => `import { peekNumber, peekSvg } from '@worldssmalleststudio/peeks';

const number = peekNumber('${WHO}'); // ${MIA}
const svg = peekSvg(number, { size: 48, title: 'Mia' });`],
    pip: [, () => `from peeks import Peek

peek = Peek.of("${WHO}")
peek.number  # ${MIA}
svg = peek.svg(size=48, title="Mia")

# The number is what to save.
again = Peek(${MIA})`],
  },
  free: {
    cargo: [, () => `use peeks::Peek;

let mia = Peek::of("${WHO}");
let taken = [mia];
let free = mia.next_free(|peek| taken.contains(&peek)).unwrap();
assert_ne!(free, mia);

// The first 50 it tries, to look them all up at once.
let many: Vec<Peek> = mia.candidates().take(50).collect();
assert_eq!(many[1], free);`],
    npm: [, () => `import {
  candidates, nextFree, peekNumber,
} from '@worldssmalleststudio/peeks';

const number = peekNumber('${WHO}');
const taken = new Set([number]); // your database

// Asks about one number at a time.
const free = await nextFree(number, (n) => taken.has(n));

// Or look up the first 50 it tries, all at once:
// SELECT peek FROM users WHERE peek IN (...)
const numbers = candidates(number, 50);
const found = new Set(numbers.filter((n) => taken.has(n)));
const same = numbers.find((n) => !found.has(n));`],
    pip: [, () => `from itertools import islice

from peeks import Peek

mia = Peek.of("${WHO}")
taken = {mia}
free = mia.next_free(lambda peek: peek in taken)
assert free not in taken

# The first 50 it tries, to look them all up at once.
many = list(islice(mia.candidates(), 50))
assert many[1] == free`],
  },
  draw: {
    cargo: [, () => `use peeks::{Peek, Svg};

let peek = Peek::of("${WHO}");

let svg = peek.svg(Svg { size: Some(48), title: Some("Mia") });
let pixels = peek.pixels();  // 12 by 12, RGBA
let bytes = peek.rgba(96);   // 96 by 96, RGBA

// With the png feature on:
// let file = peek.png(96);`],
    npm: [, () => `import {
  isPeekNumber, peekDataUrl, peekNumber, peekPixels, peekSvg,
} from '@worldssmalleststudio/peeks';

const number = peekNumber('${WHO}');
const svg = peekSvg(number, { size: 48, title: 'Mia' });

// For <img> or CSS.
const url = peekDataUrl(number, { size: 48 });

// For new ImageData(pixels, 96).
const pixels = peekPixels(number, 96);

// For a number that comes from outside, like a request.
isPeekNumber(number); // true
isPeekNumber('mia');  // false`],
    pip: [, () => `from peeks import Peek

peek = Peek.of("${WHO}")

svg = peek.svg(size=48, title="Mia")
url = peek.data_url(size=48)
file = peek.png(96)
raw = peek.rgba(96)`],
  },
  motion: {
    cargo: [, () => `use peeks::motion::{
    DUCK_MS, HIDDEN, HOP_MS, SLIDE_MS, SLIDE_MS_PER_PIXEL,
    SLIDE_OVERSHOOT,
};
use peeks::Peek;
use std::time::Instant;

// The offset, so many milliseconds after the move began.
fn slide_in(ms: f64) -> i32 {
    let all = SLIDE_MS + SLIDE_MS_PER_PIXEL * HIDDEN as u32;
    let u = (ms / f64::from(all)).min(1.0) - 1.0;
    let s = SLIDE_OVERSHOOT;
    let left = -((s + 1.0) * u * u * u + s * u * u);
    (f64::from(HIDDEN) * left).round() as i32
}
fn duck(ms: f64) -> i32 {
    let t = (ms / f64::from(DUCK_MS)).min(1.0);
    (f64::from(HIDDEN) * t * t).round() as i32
}
fn hop(ms: f64) -> i32 {
    if ms * 2.0 < f64::from(HOP_MS) { -1 } else { 0 }
}

let peek = Peek::of("${WHO}");
let edge = peek.edge(); // Edge::${peekEdge(MIA)[0].toUpperCase() + peekEdge(MIA).slice(1)}
let began = Instant::now();

// Then, each time your app draws:
let ms = began.elapsed().as_secs_f64() * 1000.0;
let pixels = peek.frame(slide_in(ms)); // 12 by 12, RGBA`],
    npm: [, () => `import { peekNumber } from '@worldssmalleststudio/peeks';
import {
  movePeek, peekFrame, peekMotion,
} from '@worldssmalleststudio/peeks/motion';

const mia = peekNumber('${WHO}');
const leo = peekNumber('leo@example.com');

// On a canvas. It slides in, and hops when pointed at.
const motion = movePeek(document.querySelector('canvas'), mia);
motion.hop();
motion.change(leo); // ducks, and comes back as Leo
motion.leave();     // ducks, and stays away
motion.stop();      // when the canvas goes away

// Or draw every frame yourself, here 96 by 96.
const own = peekMotion(mia, (number, offset) => {
  const pixels = peekFrame(number, offset, 96);
  context.putImageData(new ImageData(pixels, 96), 0, 0);
});
own.slideIn(mia);`],
    react: [, () => `import { useState } from 'react';
import { pairsOf, withPair } from '@worldssmalleststudio/peeks';
import { Peek } from '@worldssmalleststudio/peeks/react';

// Press it: it ducks, and comes back in other colours.
export function Avatar({ number }) {
  const [peek, setPeek] = useState(number);
  const pairs = pairsOf(peek);
  const any = () => pairs[Math.floor(Math.random() * pairs.length)];

  return (
    <button onClick={() => setPeek(withPair(peek, any()))}>
      <Peek number={peek} size={72} title="Other colours" motion />
    </button>
  );
}`],
    pip: [, () => `from time import monotonic

from peeks import Peek
from peeks.motion import (
    DUCK_MS, HIDDEN, HOP_MS, SLIDE_MS, SLIDE_MS_PER_PIXEL,
    SLIDE_OVERSHOOT,
)

# The offset, so many milliseconds after the move began.
def slide_in(ms):
    u = min(ms / (SLIDE_MS + SLIDE_MS_PER_PIXEL * HIDDEN), 1) - 1
    s = SLIDE_OVERSHOOT
    return round(-HIDDEN * ((s + 1) * u**3 + s * u**2))

def duck(ms):
    return round(HIDDEN * min(ms / DUCK_MS, 1) ** 2)

def hop(ms):
    return -1 if ms * 2 < HOP_MS else 0

peek = Peek.of("${WHO}")
peek.edge  # ${peekEdge(MIA)}
began = monotonic()

# Then, each time your app draws:
ms = (monotonic() - began) * 1000
raw = peek.frame(slide_in(ms), 96)  # RGBA bytes, 96 by 96`],
  },
  list: {
    react: [, () => `import { useState } from 'react';
import { Peek } from '@worldssmalleststudio/peeks/react';

// Point at the row, and its Peek hops.
export function Row({ user }) {
  const [hovered, setHovered] = useState(false);

  return (
    <button
      onPointerEnter={() => setHovered(true)}
      onPointerLeave={() => setHovered(false)}
    >
      <Peek number={user.peek} size={24} motion="hop" hop={hovered} />
      {user.name}
    </button>
  );
}`],
  },
  svg: {
    npm: [, () => `import { writeFileSync } from 'node:fs';
import { peekNumber } from '@worldssmalleststudio/peeks';
import {
  peekMovingSvg,
} from '@worldssmalleststudio/peeks/motion';

const number = peekNumber('${WHO}');
const svg = peekMovingSvg(number, { size: 96, title: 'Mia' });

// Then: <img src="mia.svg" alt="Mia">
writeFileSync('mia.svg', svg);`],
    react: [, () => `import {
  peekMovingSvg,
} from '@worldssmalleststudio/peeks/motion';

export function Avatar({ number, name }) {
  const svg = peekMovingSvg(number, { size: 96 });
  const src = 'data:image/svg+xml,' + encodeURIComponent(svg);
  return <img src={src} width={96} height={96} alt={name} />;
}`],
  },
  pair: {
    cargo: [, () => `use peeks::Peek;

let peek = Peek::of("${WHO}");
let other = peek.with_pair(${picked}).unwrap();

let choices: Vec<Peek> = peek
    .pairs()
    .filter_map(|pair| peek.with_pair(pair))
    .collect();
assert_eq!(choices.len(), ${PAIRS.length});`],
    npm: [, () => `import {
  pairsOf, peekNumber, withPair,
} from '@worldssmalleststudio/peeks';

const number = peekNumber('${WHO}');
const other = withPair(number, ${picked});

const choices = pairsOf(number)
  .map((pair) => withPair(number, pair));`],
    pip: [, () => `from peeks import Peek

peek = Peek.of("${WHO}")
other = peek.with_pair(${picked})

choices = [peek.with_pair(pair) for pair in peek.pairs]`],
  },
  rank: {
    cargo: [, () => `use peeks::{Peek, RANKS};

let peek = Peek::of("${WHO}");
let rank = &RANKS[peek.rank()];
println!("{}, {:.0} in 1,000", rank.name, rank.chance);

let pose = peek.parts().pose.name; // "${partsOf(MIA).pose.name}"
let item = peek.wears(); // None, or for example Some("crown")`],
    npm: [, () => `import {
  RANKS, partsOf, peekNumber, rankOf, wears,
} from '@worldssmalleststudio/peeks';

const number = peekNumber('${WHO}');
const rank = RANKS[rankOf(number)];
console.log(\`\${rank.name}, \${Math.round(rank.chance)} in 1,000\`);

const pose = partsOf(number).pose.name; // '${partsOf(MIA).pose.name}'
const item = wears(number); // null, or for example 'crown'`],
    pip: [, () => `from peeks import RANKS, Peek

peek = Peek.of("${WHO}")
rank = RANKS[peek.rank]
print(f"{rank.name}, {rank.chance:.0f} in 1,000")

pose = peek.parts.pose.name  # ${partsOf(MIA).pose.name}
item = peek.wears  # None, or for example "crown"`],
  },
};

/* name, what it gives back, what it does */
const LISTS = 'All the choices for each part: `{ name, chance, stars }`.';
const API = {
  cargo: [
    ['Get a Peek', [
      ['Peek::from_id(id)', 'Peek', 'For a user id that counts up: 0, 1, 2 and so on. All different until a rank is full.'],
      ['Peek::of(text)', 'Peek', 'For an email, user id or other text.'],
      ['Peek::from_number(n)', 'Option<Peek>', 'Brings back a saved number. `None` if there is no such Peek.'],
      ['peek.number()', 'u32', 'What to save.'],
    ]],
    ['Draw it', [
      ['peek.svg(Svg { size, title })', 'String', 'SVG text. Hidden from screen readers unless it has a title.'],
      ['peek.pixels()', '[[u8; 4]; 144]', 'The 12 by 12 RGBA pixels, row by row.'],
      ['peek.rgba(size)', 'Vec<u8>', 'RGBA bytes, `size` pixels wide and high.'],
      ['peek.png(size)', 'Vec<u8>', 'A PNG file. Needs the `png` feature, and that needs `std`.'],
    ]],
    ['Colours and ranks', [
      ['pairs()', 'iterator of Pair', () => `The ${PAIRS.length} colour pairs: \`{ hair, face, dark }\`.`],
      ['peek.pair()', 'u32', 'Which pair it has.'],
      ['peek.pairs()', 'iterator of u32', 'All the pairs its face comes in.'],
      ['peek.with_pair(pair)', 'Option<Peek>', 'The same face in another pair. `None` if it does not come in that one.'],
      ['RANKS', '', 'The ranks: `{ name, chance, room }`, with the chance out of 1,000.'],
      ['peek.rank()', 'usize', 'Which rank it has, as a position in `RANKS`.'],
      ['peek.stars()', 'u32', 'How many stars it has. They decide the rank.'],
      ['peek.parts()', 'Parts', 'Its four parts: `{ pose, wear, head, eyes }`.'],
      ['peek.wears()', 'Option<&str>', 'What it wears, like `"crown"`, or how its hair is dyed or taped, like `"dyed tips"`. If neither, the same as `on_face`.'],
      ['peek.on_face()', 'Option<&str>', 'Its tears, sticker or muffler, like `"big tear"`. These come with set 3.'],
      ['POSES, WEAR, HEADS, EYES', '', LISTS],
    ]],
    ['Find a free one', [
      ['peek.next_free(is_taken)', 'Option<Peek>', 'The first Peek that is not taken, starting with this one.'],
      ['peek.candidates()', 'iterator of Peek', 'The Peeks `next_free` tries, in order. For async checks, or to look up many at once with `.take(50)`.'],
    ]],
    ['Move it', [
      ['peek.frame(offset)', '[[u8; 4]; 144]', 'Like `pixels`, that many pixels behind its edge. 0 is in place, 12 is only hair.'],
      ['peek.edge()', 'Edge', 'The side it comes in from: `Bottom`, `Top`, `Left` or `Right`.'],
      ['peeks::motion', '', 'The timing: `HIDDEN`, `SLIDE_MS`, `SLIDE_MS_PER_PIXEL`, `SLIDE_OVERSHOOT`, `DUCK_MS` and `HOP_MS`.'],
    ]],
    ['The rest', [
      ['COUNT', 'u32', () => `${fmt(PEEK_COUNT)}. Numbers go from 0 to one below it.`],
      ['set_for(&joined, &upgrades)', 'u32', 'The set for somebody who joined at that time, when you save no numbers.'],
      ['Peek::of_set(text, set)', 'Option<Peek>', 'Like `Peek::of`, with the designs up to that set. There are `Peek::from_id_of_set` and `candidates_of_set` too.'],
      ['NEWEST_SET, DEFAULT_SET', 'u32', () => `The newest set, now ${NEWEST_SET}, and the one you get without asking: 2.`],
    ]],
    ['', 'No dependencies and no `std`, only `alloc`.'],
  ],
  npm: [
    ['Get a number', [
      ['peekNumberFromId(id, set)', 'number', 'For an id that counts up: 0, 1, 2 and so on. Never the same one twice until a rank is full.'],
      ['peekNumber(text, set)', 'number', 'For an email, user id or other text. For a numeric id that does not count up, use `peekNumber(String(id))`.'],
      ['isPeekNumber(value)', 'boolean', 'If it is a whole number that exists. For what comes from outside, like a request.'],
    ]],
    ['Draw it', [
      ['peekSvg(number, { size, title })', 'string', 'SVG text. Hidden from screen readers unless it has a title.'],
      ['peekDataUrl(number, { size, title })', 'string', 'The same as a `data:` URL, for `<img>` or CSS.'],
      ['peekPixels(number, size)', 'Uint8ClampedArray', 'RGBA bytes, ready for `new ImageData(pixels, size)`. 12 by 12 unless you give a size.'],
    ]],
    ['Colours and ranks', [
      ['PAIRS', '', () => `The ${PAIRS.length} colour pairs: \`{ hair, face, dark }\`.`],
      ['pairOf(number)', 'number', 'Which pair a Peek has.'],
      ['pairsOf(number)', 'number[]', 'All the pairs its face comes in.'],
      ['withPair(number, pair)', 'number', 'The same face in another pair.'],
      ['RANKS', '', 'The ranks: `{ name, chance, room }`, with the chance out of 1,000.'],
      ['rankOf(number)', 'number', 'Which rank a Peek has, as a position in `RANKS`.'],
      ['starsOf(number)', 'number', 'How many stars a Peek has. They decide the rank.'],
      ['partsOf(number)', 'Parts', 'Its four parts: `{ pose, wear, head, eyes }`, each `{ name, chance, stars }`.'],
      ['wears(number)', 'string | null', "What a Peek wears, like `'crown'`, or how its hair is dyed or taped, like `'dyed tips'`. If neither, the same as `onFace`."],
      ['onFace(number)', 'string | null', "Its tears, sticker or muffler, like `'big tear'`. These come with set 3."],
      ['POSES, WEAR, HEADS, EYES', '', LISTS],
    ]],
    ['Find a free one', [
      ['nextFree(number, isTaken, set)', 'Promise<number | null>', 'The first number that is not taken. `isTaken` may be async.'],
      ['candidates(number, count, set)', 'number[]', 'The first so many that `nextFree` tries, in the same order, to ask your database about all at once. Fewer only if there are no more.'],
    ]],
    ["Move it, from '@worldssmalleststudio/peeks/motion'", [
      ['movePeek(canvas, number)', 'PeekMotion', 'Slides in on a canvas, and hops when somebody points at it.'],
      ['peekMotion(number, show)', 'PeekMotion', 'The same for your own drawing. It calls `show(number, offset)` for every new frame.'],
      ['PeekMotion', '', '`slideIn(number, from)`, `change(number)`, `leave()`, `hop()` and `stop()`.'],
      ['peekFrame(number, offset, size)', 'Uint8ClampedArray', 'Like `peekPixels`, that many pixels behind its edge. 0 is in place, 12 is only hair.'],
      ['peekMovingSvg(number, { size, title })', 'string', 'An SVG that slides in once by itself, also inside an `<img>`.'],
      ['peekEdge(number)', 'string', "The side it comes in from: `'bottom'`, `'top'`, `'left'` or `'right'`. This one is in `'@worldssmalleststudio/peeks'`."],
    ]],
    ['The rest', [
      ['PEEK_COUNT', 'number', () => `${fmt(PEEK_COUNT)}. Numbers go from 0 to one below it.`],
      ['setFor(joined, upgrades)', 'number', 'The set for somebody who joined at that time, when you save no numbers. Pass it on to `peekNumber`, `peekNumberFromId`, `nextFree` or `candidates`.'],
      ['NEWEST_SET', 'number', () => `How many sets there are. Now ${NEWEST_SET}.`],
    ]],
    ['', 'No dependencies, and no DOM needed, so it runs in browsers, on servers and at the edge. ES modules with types. Functions that take a Peek number throw a `RangeError` for anything else, and `isPeekNumber` tells you first.'],
  ],
  react: [
    ["<Peek /> from '@worldssmalleststudio/peeks/react'", [
      ['number', 'number', 'A Peek number, from `peekNumberFromId` or one you saved.'],
      ['name', 'string', 'Or an email, user id or other text. Give one of the two.'],
      ['set', 'number', 'Which designs a name may get. Only with `name`.'],
      ['size', 'number | string', 'Width and height. 48 unless you say so. Use multiples of 12, like 24, 36 and 48, or some squares come out wider than others.'],
      ['motion', "boolean | 'hop'", "It slides in, hops when somebody points at it, and ducks when it changes. With `'hop'` it does not slide in."],
      ['hop', 'boolean', 'With `motion`: it hops each time this becomes `true`, and no longer when somebody points at the Peek itself.'],
      ['title', 'string', 'Read out by screen readers. Leave it out when the name is already next to the picture.'],
      ['...props', '', 'Everything else goes on to the `<svg>`, like `className` and `style`.'],
    ]],
    ['', 'It draws one `<svg>` and has no state of its own, so it works in server components. Needs React 18 or later.'],
  ],
  pip: [
    ['Get a Peek', [
      ['Peek.from_id(id, set=2)', 'Peek', 'For a user id that counts up: 0, 1, 2 and so on. All different until a rank is full.'],
      ['Peek.of(text, set=2)', 'Peek', 'For an email, user id or other text.'],
      ['Peek(number)', 'Peek', 'Brings back a saved number. Raises a `ValueError` if there is no such Peek.'],
      ['peek.number', 'int', 'What to save.'],
    ]],
    ['Draw it', [
      ['peek.svg(size=None, title=None)', 'str', 'SVG text. Hidden from screen readers unless it has a title.'],
      ['peek.data_url(size=None, title=None)', 'str', 'The same as a `data:` URL.'],
      ['peek.png(size=12)', 'bytes', 'A PNG file, `size` pixels wide and high.'],
      ['peek.rgba(size=12)', 'bytes', 'RGBA bytes, `size` pixels wide and high.'],
    ]],
    ['Colours and ranks', [
      ['PAIRS', '', () => `The ${PAIRS.length} colour pairs: \`hair\`, \`face\` and \`dark\`.`],
      ['peek.pair', 'int', 'Which pair it has.'],
      ['peek.pairs', 'tuple[int, ...]', 'All the pairs its face comes in.'],
      ['peek.with_pair(pair)', 'Peek', 'The same face in another pair.'],
      ['RANKS', '', 'The ranks: `name`, `chance` and `room`, with the chance out of 1,000.'],
      ['peek.rank', 'int', 'Which rank it has, as a position in `RANKS`.'],
      ['peek.stars', 'int', 'How many stars it has. They decide the rank.'],
      ['peek.parts', 'Parts', 'Its four parts: `pose`, `wear`, `head` and `eyes`.'],
      ['peek.wears', 'str | None', 'What it wears, like `"crown"`, or how its hair is dyed or taped, like `"dyed tips"`. If neither, the same as `on_face`.'],
      ['peek.on_face', 'str | None', 'Its tears, sticker or muffler, like `"big tear"`. These come with set 3.'],
      ['POSES, WEAR, HEADS, EYES', '', 'All the choices for each part: `name`, `chance` and `stars`.'],
    ]],
    ['Find a free one', [
      ['peek.next_free(is_taken, set=2)', 'Peek | None', 'The first Peek that is not taken, starting with this one.'],
      ['peek.candidates(set=2)', 'Iterator[Peek]', 'The Peeks `next_free` tries, in order. For async checks, or to look up many at once with `islice`.'],
    ]],
    ['Move it', [
      ['peek.frame(offset, size=12)', 'bytes', 'Like `rgba`, that many pixels behind its edge. 0 is in place, 12 is only hair.'],
      ['peek.edge', 'str', 'The side it comes in from: `"bottom"`, `"top"`, `"left"` or `"right"`.'],
      ['peeks.motion', '', 'The timing: `HIDDEN`, `SLIDE_MS`, `SLIDE_MS_PER_PIXEL`, `SLIDE_OVERSHOOT`, `DUCK_MS` and `HOP_MS`.'],
    ]],
    ['The rest', [
      ['COUNT', 'int', () => `${fmt(PEEK_COUNT)}. Numbers go from 0 to one below it.`],
      ['set_for(joined, upgrades)', 'int', 'The set for somebody who joined at that time, when you save no numbers. Pass it on to `Peek.of`, `Peek.from_id` or `next_free`.'],
      ['NEWEST_SET', 'int', () => `How many sets there are. Now ${NEWEST_SET}.`],
    ]],
    ['', 'No dependencies. Needs Python 3.11 or later.'],
  ],
};

/* text with `code` in it */
function rich(el, text) { (typeof text === 'function' ? text() : text).split('`').forEach((t, i) => el.append(i % 2 ? make('code', '', t) : t)); return el; }

let lang = 'cargo';
try { if (LANGS[localStorage.peeksLang]) lang = localStorage.peeksLang; } catch { /* fine without */ }
const COPY = '<svg class="i"><use href="#i-copy"/></svg><span>Copy</span>';
function copyButton(text) { const b = make('button', 'act on-dark'); b.type = 'button'; b.innerHTML = COPY; b.addEventListener('click', () => copy(b, text())); return b; }

const blocks = all('[data-code]').map((el, at) => {
  const key = el.dataset.code, api = key === 'api', langs = Object.keys(LANGS).filter((l) => (api ? API : CODE[key])[l]);
  const bar = make('div', 'langs'), panel = make('div'); bar.setAttribute('role', 'tablist'); bar.setAttribute('aria-label', 'Language');
  panel.setAttribute('role', 'tabpanel'); panel.id = 'panel-' + at;
  const now = () => (langs.includes(lang) ? lang : langs.includes('npm') ? 'npm' : langs[0]);
  const tabs = langs.map((l, i) => {
    const b = make('button', '', LANGS[l]); b.type = 'button'; b.id = `tab-${at}-${l}`; b.setAttribute('role', 'tab'); b.setAttribute('aria-controls', panel.id);
    b.addEventListener('click', () => choose(l === 'html' ? 'npm' : l, b)); /* only one block has HTML: for the others it means npm */
    b.addEventListener('keydown', (e) => { const d = { ArrowRight: 1, ArrowLeft: -1 }[e.key]; if (d) { e.preventDefault(); const j = (i + d + langs.length) % langs.length; tabs[j].focus(); choose(langs[j], tabs[j]); } });
    bar.append(b); return b;
  });
  const mark = make('i', 'mark'); mark.setAttribute('role', 'presentation'); bar.append(mark);
  el.append(bar, panel);
  let cmd, src, who;
  if (!api) {
    if (CODE[key][langs[0]][0]) { const row = make('div', 'cmd'); cmd = make('code'); row.append(cmd, copyButton(() => cmd.textContent)); row.lastChild.classList.remove('on-dark'); panel.append(row); }
    const box = make('div', 'src'), pre = make('pre'); src = make('code'); pre.tabIndex = 0; pre.append(src); box.append(pre, copyButton(() => src.textContent)); panel.append(box);
    if (CODE[key].shows) { const [n, say] = CODE[key].shows(), s = make('div', 'shown'); s.append(peek(n), make('span', '', say)); el.append(s);
      who = views.get(s.firstChild); s.addEventListener('pointerenter', () => who.hop()); who.cv.addEventListener('click', () => who.duck());
      all('.act', panel).forEach((b) => b.addEventListener('click', () => who.hop()));
    }
  }
  const block = { key, el, show, bar, measure, line, swap, now, near: at < 2, dirty: true };
  function show() {
    block.dirty = false;
    const l = now();
    tabs.forEach((b, i) => { const on = langs[i] === l; b.setAttribute('aria-selected', on); b.tabIndex = on ? 0 : -1; if (on) panel.setAttribute('aria-labelledby', b.id); });
    if (!api) { const [tool, text] = CODE[key][l]; if (cmd) cmd.textContent = INSTALL[tool]; paintCode(src, text()); return; }
    const frag = document.createDocumentFragment();
    for (const [title, rows] of API[l]) {
      if (typeof rows === 'string') { frag.append(rich(make('p', 'after'), rows)); continue; }
      const dl = make('dl', 'api'); frag.append(make('h3', '', title), dl);
      for (const [name, gives, text] of rows) {
        const dt = make('dt'); dt.append(make('code', '', name)); if (gives) dt.append(' ', make('span', '', gives));
        dl.append(dt, rich(make('dd'), text));
      }
    }
    panel.replaceChildren(frag);
  }
  /* cached tab geometry avoids forced reflows when switching languages */
  const tabMetrics = new Map();
  function measure() {
    for (let i = 0; i < langs.length; i++) {
      const b = tabs[i];
      tabMetrics.set(langs[i], { x: b.offsetLeft, w: b.offsetWidth });
    }
  }
  /* the yellow line sits under the chosen language and slides to the next one */
  function line() {
    const m = tabMetrics.get(now());
    if (m) mark.style.transform = `translateX(${m.x}px) scaleX(${m.w / 100})`;
  }
  /* new code comes in from the side of its tab; the Peek under it ducks, and is the same one again */
  function swap(way, inView) {
    if (calm.matches || !inView) return;
    for (const e of api ? [panel] : [cmd, src.parentNode]) if (e) e.animate([{ opacity: 0, transform: `translateX(${way * 12}px)` }, { opacity: 1, transform: 'none' }], { duration: 220, easing: 'cubic-bezier(0.23, 1, 0.32, 1)' });
    if (who) who.duck();
  }
  return block;
});
const blockByEl = new Map(blocks.map((b) => [b.el, b]));
const blockIO = new IntersectionObserver((es) => {
  for (const e of es) {
    const b = blockByEl.get(e.target);
    if (!b) continue;
    b.near = e.isIntersecting;
    if (b.near && b.dirty) b.show();
  }
}, { rootMargin: '500px 0px' });
blocks.forEach((b) => blockIO.observe(b.el));
const sayEls = all('[data-say]'), onlyEls = all('[data-only]').map((e) => ({ e, langs: new Set(e.dataset.only.split(' ')) }));
/* one choice for the whole page, and the tab you pressed stays where it is */
function choose(l, from) {
  const y = from ? from.getBoundingClientRect().top : 0;
  const was = blocks.map((b) => b.now()), order = Object.keys(LANGS), way = Math.sign(order.indexOf(l) - order.indexOf(lang));
  lang = l; try { localStorage.peeksLang = l; } catch { /* fine without */ }
  blocks.forEach((b) => { if (b.near) b.show(); else b.dirty = true; });
  const l3 = l === 'react' ? 'npm' : l;
  for (let i = 0; i < sayEls.length; i++) sayEls[i].textContent = SAY[sayEls[i].dataset.say][l3];
  for (let i = 0; i < onlyEls.length; i++) onlyEls[i].e.hidden = !onlyEls[i].langs.has(l);
  if (mo.run) frameSay();
  blocks.forEach((b) => b.line());
  if (from) {
    scrollBy({ top: from.getBoundingClientRect().top - y, behavior: 'instant' });
    const vis = blocks.map((b) => { const r = b.el.getBoundingClientRect(); return r.bottom >= 0 && r.top <= innerHeight; });
    blocks.forEach((b, i) => { if (b.now() !== was[i]) b.swap(way, vis[i]); });
  }
}
choose(lang); pick(picked);

/* ---------- where you are ---------- */

const tocLinks = all('.toc a'), toc = new Map(tocLinks.map((a) => [a.hash.slice(1), a])), near = new Set(), parts = all('main > section');
/* one square for the whole list, and it glides to where you are */
const dot = make('i', 'dot'), list = document.querySelector('.toc'); list.append(dot);
const tocY = new Map();
let activeToc = tocLinks[0];
function measureAll() {
  for (let i = 0; i < blocks.length; i++) blocks[i].measure();
  for (let i = 0; i < tocLinks.length; i++) {
    const a = tocLinks[i];
    tocY.set(a, a.offsetTop + a.offsetHeight / 2 - 4);
  }
}
const glide = () => {
  const y = tocY.get(activeToc);
  if (y !== undefined) dot.style.transform = `translateY(${y}px)`;
};
const io = new IntersectionObserver((es) => {
  for (const e of es) near[e.isIntersecting ? 'add' : 'delete'](e.target);
  const here = parts.find((s) => near.has(s));
  if (here) {
    activeToc = toc.get(here.id) || activeToc;
    toc.forEach((a, id) => { if (id === here.id) a.setAttribute('aria-current', 'true'); else a.removeAttribute('aria-current'); });
    glide();
  }
}, { rootMargin: '-25% 0px -65% 0px' });
parts.forEach((s) => io.observe(s));
/* put the lines and the square in place without a slide: batch reads first, then cached writes */
let stillRaf = 0;
function settle() {
  measureAll();
  document.body.classList.add('still');
  for (let i = 0; i < blocks.length; i++) blocks[i].line();
  glide();
  cancelAnimationFrame(stillRaf);
  stillRaf = requestAnimationFrame(() => { document.body.classList.remove('still'); });
}
let width = 0;
new ResizeObserver(() => { if (innerWidth !== width) { width = innerWidth; settle(); } }).observe(document.body);
document.fonts.ready.then(settle);
/* the page grew while this ran, so go to the linked part again */
if (location.hash) { const t = document.getElementById(location.hash.slice(1)); if (t) t.scrollIntoView({ behavior: 'instant' }); }
window.peeksDocs = { get moving() { return moving.size; }, views };
})();
