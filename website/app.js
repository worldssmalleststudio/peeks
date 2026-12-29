/* Peeks site. Every face, number, rank and colour comes from the real npm package, in peeks.bundle.js (loaded before this file). */
(() => {
'use strict';
const { PAIRS, PEEK_COUNT, RANKS, POSES, WEAR, HEADS, EYES, drawAt, pairOf, pairsOf, partsOf, peekEdge, peekNumber, peekNumberFromId, peekPixels, peekSvg, rankOf, wears, withPair } = Peeks;
const { FACES, IDS, INSTALL, View, backOut, calm, copy, fmt, moving, onSeen, packPixels, paintCode, rgba, sample, tile, wake } = PeeksKit;
const LIGHT = PAIRS.filter((p) => !p.dark).length;
/* the parts of a Peek as positions: p way in, w wearing, h head, e eyes */
const kindOf = (n) => { const q = partsOf(n); return { p: POSES.indexOf(q.pose), w: WEAR.indexOf(q.wear), h: HEADS.indexOf(q.head), e: EYES.indexOf(q.eyes), wears: wears(n) }; };
const $ = (id) => document.getElementById(id);

/* ---------- dither ---------- */

/* Order-preserving Bayer matrix, used for every dithered edge. */
const BAYER = [0, 32, 8, 40, 2, 34, 10, 42, 48, 16, 56, 24, 50, 18, 58, 26, 12, 44, 4, 36, 14, 46, 6, 38, 60, 28, 52, 20, 62, 30, 54, 22, 3, 35, 11, 43, 1, 33, 9, 41, 51, 19, 59, 27, 49, 17, 57, 25, 15, 47, 7, 39, 13, 45, 5, 37, 63, 31, 55, 23, 61, 29, 53, 21];
const bayer = (x, y) => (BAYER[(y & 7) * 8 + (x & 7)] + 0.5) / 64;

/* ---------- state ---------- */

const you = { name: 'wade', pair: null, empty: false };
/* A hood or a ghost does not come in the dark pairs, and dyed hair only in those where the dye is strong. */
const inPair = (n, pair) => (pairsOf(n).includes(pair) ? withPair(n, pair) : n);
const numberOf = () => { const n = peekNumber(you.name); return you.pair === null ? n : inPair(n, you.pair); };
let N = peekNumber(you.name);
const short = (s, max = 26) => { const t = s.trim(), c = [...t]; return c.length > max ? c.slice(0, max - 1).join('') + '\u2026' : t; };

/* anything not in here is said as it is, with an article */
const WEAR_SAY = { wizard: 'a wizard hat', party: 'a party hat', cowboy: 'a cowboy hat', tophat: 'a top hat', propeller: 'a propeller cap', flowers: 'flowers', flames: 'flames for hair', ninja: 'a ninja mask', shades: 'shades', glasses3d: '3D glasses', patch: 'an eye patch', 'upside-down shoe': 'an upside-down shoe', 'classic shades': 'classic shades', aviators: 'aviators', 'round glasses': 'round glasses', 'ski goggles': 'ski goggles' };
const DYE_SAY = { 'dyed half': 'hair in two colours', 'dyed tips': 'dyed tips', 'slanted dye': 'dye cut on a slant', 'grown-out roots': 'grown-out roots', 'dyed roots': 'dyed roots', 'checked hair': 'checked hair', 'cow spots': 'cow spots in the hair', 'dyed front locks': 'two dyed front locks', 'round spot': 'a round spot in the hair' };
const NO_EYES = new Set(['shades', 'glasses3d', 'classic shades', 'aviators', 'round glasses', 'ski goggles']);
const EYES_SAY = ['both eyes open', 'one eye winking', 'Boom eyes', 'UwU eyes', 'tears', 'a sticker on the cheek', 'a knitted muffler', 'a muffler up to the nose', 'a muffler with a hanging end'];
function why(n) {
  const k = kindOf(n);
  const bits = [['Facing front', 'Turned sideways', 'Hanging upside down', 'Stepping in from the side'][k.p]];
  if (k.w === 4) bits.push('as a ghost'); else if (k.w === 3) bits.push('in a ' + k.wears); else if (k.w) bits.push('wearing ' + (WEAR_SAY[k.wears] || 'a ' + k.wears));
  if (k.h === 2) bits.push(DYE_SAY[k.wears] || 'a ' + k.wears); else if (k.h === 3) bits.push(k.wears); else if (k.h) bits.push('ears or a tuft'); else if (!k.w) bits.push('plain hair');
  bits.push(NO_EYES.has(k.wears) ? 'eyes hidden' : k.wears === 'patch' ? 'one eye hidden' : EYES_SAY[k.e]);
  return bits.join(', ') + '.';
}

/* ---------- hero ---------- */

const fringeCx = $('fringe').getContext('2d'), FW = 12, FH = 72;
const fringeIm = fringeCx.createImageData(FW, FH), fringeOut = new Uint32Array(fringeIm.data.buffer);
function paintFringe(v) {
  /* the tile's left column falls apart into the page */
  for (let y = 0; y < FH; y++) {
    const c = sample(v.a, 0, Math.floor(y / 6), v.off);
    for (let x = 0; x < FW; x++) {
      const d = (x + 0.5) / FW;
      fringeOut[y * FW + x] = d * d * 0.7 > bayer(x, y) ? c : 0;
    }
  }
  fringeCx.putImageData(fringeIm, 0, 0);
}
const stage = new View($('stage-peek'), paintFringe);
const logo = new View($('logo-peek')), barPeek = new View($('bar-peek'));

const OTHERS = ['juno', 'eryk', 'kofi', 'margot', 'diego', 'eli', 'rhea', 'iris'];
OTHERS.forEach((name) => {
  const b = document.createElement('button');
  b.type = 'button'; b.className = 'other';
  const c = tile(), v = new View(c); v.set(peekNumber(name));
  const s = document.createElement('span'); s.textContent = name[0].toUpperCase() + name.slice(1);
  b.append(c, s);
  b.addEventListener('pointerenter', () => v.hop());
  b.addEventListener('click', () => { setName(name, 12); $('name').value = $('name2').value = name; });
  $('others').append(b);
});

function readout() {
  const t = rankOf(N);
  if (you.empty) {
    $('rank').textContent = 'Nobody yet'; $('num').textContent = ''; $('why').textContent = 'Type a name and someone will turn up.';
    $('rank').classList.remove('mythic');
  } else {
    $('rank').textContent = RANKS[t].name; $('num').textContent = '#' + N; $('why').textContent = why(N);
    $('rank').classList.toggle('mythic', t === 4);
  }
  for (const id of ['save', 'copy-svg', 'copy-link']) $(id).disabled = you.empty;
  $('bar-rank').textContent = you.empty ? '' : RANKS[t].name;
  $('stage').setAttribute('aria-label', you.empty ? 'Nobody here yet' : `The Peek for ${short(you.name)}: ${RANKS[t].name}. ${why(N)} Press to poke it.`);
}

/* ---------- colours ---------- */

/* Single composite canvas for every colour-pair swatch: 1 GPU texture instead of one for each,
   with transparent hit-target buttons above for focus rings, selection outline and keyboard nav. */
const wallEl = $('wall');
const wallCv = document.createElement('canvas');
wallCv.className = 'px wall-cv';
wallCv.setAttribute('aria-hidden', 'true');
wallEl.append(wallCv);
const wallCx = wallCv.getContext('2d');
const PAIR_HAIR = new Uint32Array(PAIRS.map((p) => rgba(p.hair)));

let wallW = 0, wallH = 0, wallOriginX = 0, wallCols = 28;
let wallIm = null, wallOut = null, wallPx = null, wallFrom = 'bottom', wallPaintedN = -1;
let wallHas = new Set(PAIRS.keys()); /* the pairs this face comes in */
let wallSeen = false, wallNear = false, wallDirty = false;

const wall = PAIRS.map(({ hair, face }, i) => {
  const b = document.createElement('button');
  b.type = 'button'; b.className = 'swatch'; b.setAttribute('role', 'radio'); b.tabIndex = -1;
  b.setAttribute('aria-label', `Hair ${hair}, face ${face}`);
  wallEl.append(b);
  const s = { b, i, x: 0, y: 0, size: 0, off: 12, plan: null };
  b.addEventListener('pointerenter', () => wallHop(s));
  b.addEventListener('click', () => pickPair(i));
  return s;
});

function wallMeasure() {
  const shown = wall.filter((s) => wallHas.has(s.i));
  if (!shown.length) return false;
  const first = shown[0].b;
  const ox = first.offsetLeft;
  let maxRight = 0, maxBot = 0, cols = 0;
  const row0Top = first.offsetTop;
  for (const s of shown) {
    const el = s.b;
    const x = el.offsetLeft - ox, y = el.offsetTop, sz = el.offsetWidth;
    s.x = x; s.y = y; s.size = sz;
    if (y === row0Top) cols++;
    if (x + sz > maxRight) maxRight = x + sz;
    if (y + sz > maxBot) maxBot = y + sz;
  }
  wallCols = cols || 28;
  const changed = maxRight !== wallW || maxBot !== wallH || ox !== wallOriginX;
  wallOriginX = ox; wallW = maxRight; wallH = maxBot;
  if (changed && wallW > 0 && wallH > 0) {
    wallCv.style.left = ox + 'px';
    wallCv.style.width = wallW + 'px';
    wallCv.style.height = wallH + 'px';
    if (wallIm) {
      wallCv.width = wallW; wallCv.height = wallH;
      wallIm = wallCx.createImageData(wallW, wallH);
      wallOut = new Uint32Array(wallIm.data.buffer);
      wallPaintAll();
    }
  }
  return changed;
}

function wallEnsureCanvas() {
  if (!wallW || !wallH) wallMeasure();
  if (wallIm || !wallW || !wallH) return !!wallIm;
  wallCv.width = wallW; wallCv.height = wallH;
  wallIm = wallCx.createImageData(wallW, wallH);
  wallOut = new Uint32Array(wallIm.data.buffer);
  if (!wallPx) wallPx = new Uint32Array(PAIRS.length * 144);
  return true;
}

/* The five colours of a bare face in every pair. They are the same for everybody. */
let wallInks = null;
function wallEnsureInks(n) {
  wallInks = new Uint32Array(PAIRS.length * 5);
  for (let i = 0; i < PAIRS.length; i++) drawAt(withPair(n, i), 0).colours.forEach((c, k) => { wallInks[i * 5 + k] = rgba('#' + c); });
}
function wallEnsurePixels(n) {
  const has = pairsOf(n).sort((a, b) => a - b), faceKey = withPair(n, has[0]); /* the same for this face in any colours */
  if (wallPaintedN === faceKey && wallPx) return;
  wallHas = new Set(has);
  /* only those are on the wall, side by side */
  wall.forEach((s, i) => { s.b.hidden = !wallHas.has(i); });
  if (!wallPx) wallPx = new Uint32Array(PAIRS.length * 144);
  /* One drawing does for all pairs, and only the colours are looked up. Things to wear bring colours of their own, so those are drawn one by one. */
  const { colours, cells } = drawAt(n, 0);
  if (colours.length === 5) {
    if (!wallInks) wallEnsureInks(n);
    for (let i = 0, at = 0; i < PAIRS.length; i++) for (let k = 0; k < 144; k++) wallPx[at++] = wallInks[i * 5 + cells[k]];
  } else for (const i of has) packPixels(withPair(n, i), wallPx, i * 144);
  wallFrom = peekEdge(n);
  wallPaintedN = faceKey;
  if (wallOut) wallOut.fill(0);
  wallMeasure();
}

function wallSample(i, x, y, off) {
  if (off) {
    if (wallFrom === 'bottom') y -= off; else if (wallFrom === 'top') y += off;
    else if (wallFrom === 'left') x += off; else x -= off;
    if (off > 0) { if (x < 0 || y < 0 || x > 11 || y > 11) return PAIR_HAIR[i]; }
    else { if (x < 0) x = 0; else if (x > 11) x = 11; if (y < 0) y = 0; else if (y > 11) y = 11; }
  }
  return wallPx[i * 144 + y * 12 + x];
}

function wallBlitTile(s) {
  if (!wallOut || !s.size) return;
  const { i, x, y, size, off } = s, out = wallOut, w = wallW;
  if (!wallHas.has(i)) return;
  if (off >= 12 || !wallPx || wallPaintedN < 0) {
    const hair = PAIR_HAIR[i];
    for (let py = 0; py < size; py++) {
      const dst = (y + py) * w + x;
      out.fill(hair, dst, dst + size);
    }
    return;
  }
  if (size % 12 === 0) {
    /* a row is a few runs of one colour, and the rows below it are copies */
    const k = size / 12, px = wallPx, o = i * 144;
    for (let r = 0; r < 12; r++) {
      const base = (y + r * k) * w + x;
      let from = 0, run = off ? wallSample(i, 0, r, off) : px[o + r * 12];
      for (let c = 1; c < 12; c++) {
        const v = off ? wallSample(i, c, r, off) : px[o + r * 12 + c];
        if (v !== run) { out.fill(run, base + from * k, base + c * k); from = c; run = v; }
      }
      out.fill(run, base + from * k, base + size);
      for (let m = 1; m < k; m++) out.copyWithin(base + m * w, base, base + size);
    }
    return;
  }
  for (let py = 0; py < size; py++) {
    const sy = Math.floor((2 * py + 1) * 12 / (2 * size));
    let dst = (y + py) * w + x;
    for (let px0 = 0; px0 < size; px0++) {
      const sx = Math.floor((2 * px0 + 1) * 12 / (2 * size));
      out[dst++] = wallSample(i, sx, sy, off);
    }
  }
}

function wallPaintAll() {
  if (!wallEnsureCanvas()) return;
  for (let i = 0; i < wall.length; i++) wallBlitTile(wall[i]);
  wallCx.putImageData(wallIm, 0, 0);
}

const wallAnim = {
  step(now) {
    if (!wallOut) return false;
    let minX = wallW, minY = wallH, maxX = 0, maxY = 0, active = 0;
    for (let i = 0; i < wall.length; i++) {
      const s = wall[i], p = s.plan;
      if (!p) continue;
      const t = (now - p.start) / p.ms;
      if (t < 0) { active++; continue; }
      let off;
      if (p.kind === 'up') off = t >= 1 ? 0 : Math.round(p.from * (1 - backOut(t)));
      else off = t >= 1 ? 0 : t < 0.5 ? -1 : 0;
      if (off !== s.off) {
        s.off = off;
        wallBlitTile(s);
        if (s.x < minX) minX = s.x;
        if (s.y < minY) minY = s.y;
        if (s.x + s.size > maxX) maxX = s.x + s.size;
        if (s.y + s.size > maxY) maxY = s.y + s.size;
      }
      if (t < 1) active++; else s.plan = null;
    }
    if (minX < maxX && minY < maxY) wallCx.putImageData(wallIm, 0, 0, minX, minY, maxX - minX, maxY - minY);
    return active > 0;
  },
};

function wallHop(s) {
  if (!wallSeen || s.plan || s.off !== 0 || calm.matches || !wallEnsureCanvas()) return;
  s.plan = { kind: 'hop', start: performance.now(), ms: 260 };
  wake(wallAnim);
}

new ResizeObserver(() => { wallMeasure(); }).observe(wallEl);

wallEl.addEventListener('keydown', (e) => {
  const i = wall.findIndex((w) => w.b === document.activeElement);
  if (i < 0) return;
  const cols = wallCols;
  const d = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: cols, ArrowUp: -cols }[e.key];
  if (!d) return;
  e.preventDefault();
  const shown = [...wallHas], j = shown[Math.min(shown.length - 1, Math.max(0, shown.indexOf(i) + d))];
  wall[j].b.focus(); pickPair(j);
});

function pickPair(i) {
  flushInputNow();
  you.pair = i; N = numberOf();
  stage.pop(N, 3); logo.set(N); barPeek.pop(N, 4); wallHop(wall[i]);
  everythingElse();
}

function drawWall(mode) {
  wallDirty = false;
  if (!wallEnsureCanvas()) return;
  wallEnsurePixels(N);
  const home = wall[pairOf(N)], now = performance.now();
  const animate = (mode === 'wave' || mode === 'type') && !calm.matches;
  let anyActive = false;
  for (let i = 0; i < wall.length; i++) {
    const s = wall[i];
    if (animate) {
      const from = mode === 'wave' ? 12 : 3;
      const d = Math.hypot(s.x - home.x, s.y - home.y) / home.size;
      s.off = from;
      s.plan = { kind: 'up', from, start: now + d * (mode === 'wave' ? 34 : 9), ms: 170 + from * 24 };
      anyActive = true;
    } else {
      s.off = 0; s.plan = null;
    }
    wallBlitTile(s);
  }
  wallCx.putImageData(wallIm, 0, 0);
  if (anyActive) wake(wallAnim);
  markWall();
}
function markWall() {
  const mine = pairOf(N);
  for (let i = 0; i < wall.length; i++) {
    const on = i === mine, b = wall[i].b;
    b.setAttribute('aria-checked', on); b.tabIndex = on ? 0 : -1;
  }
}

new IntersectionObserver((es) => {
  wallNear = es[0].isIntersecting;
  if (wallNear) {
    if (!wallSeen) {
      wallEnsureCanvas();
      wallPaintAll();
    } else if (wallDirty) {
      drawWall('still');
    }
  }
}, { rootMargin: '180px 0px' }).observe(wallEl);

/* ---------- one id, one Peek ---------- */

/* Ten users at a time. Their ids go straight into the package, and nothing is remembered between them
   except the tally under the row, which counts the different Peeks for real. */
const queue = [], different = new Set();
let dealt = 0;
for (let i = 0; i < 10; i++) {
  const el = document.createElement('div'), c = tile(), v = new View(c), b = document.createElement('b');
  el.className = 'place'; el.append(c, b); $('queue').append(el);
  el.addEventListener('pointerenter', () => v.hop());
  queue.push({ v, b, n: 0 });
}
function deal() {
  const first = dealt === 0;
  queue.forEach((q, i) => {
    const id = ++dealt;
    q.n = peekNumberFromId(id); different.add(q.n); q.b.textContent = 'User ' + fmt(id);
    if (first) q.v.hide(q.n); else q.v.duck(q.n, i * 26);
  });
  $('same-say').textContent = `${fmt(dealt)} users. ${fmt(different.size)} different faces. 0 lookups.`;
}
deal();
onSeen($('queue'), () => queue.forEach((q, i) => q.v.pop(undefined, 12, i * 45)), '-10% 0px');
$('same-add').addEventListener('click', deal);
$('copy-line').addEventListener('click', () => copy($('copy-line'), $('line').textContent));

/* ---------- crowd ---------- */

/* A stadium. User 0 is in the front row, drawn 8 screen pixels per Peek pixel; every row behind is smaller,
   always by a whole number, so no face is ever blurred. The far rows thin out in an ordered dither. */
const DARK = rgba('#111113'), SEAT = rgba('#1F1F24');
const hasRIC = typeof requestIdleCallback === 'function';
const crowd = { w: 0, h: 0, rows: [], seats: [], count: 0, at: 0, has: new Map(), done: false, started: false, show: -1, job: 0, idle: 0, counts: [0, 0, 0, 0, 0] };
const ccv = $('crowd-cv'), ccx = ccv.getContext('2d', { alpha: false });
const carpetEl = $('carpet'), filterEl = $('filter'), lensEl = $('lens'), spotEl = $('spot'), barEl = $('bar');
const lensIdEl = $('lens-id'), lensRankEl = $('lens-rank');
let carpetTop = 0, filterH = 48, lensW = 0, lensH = 0, crowdRect = null;
addEventListener('scroll', () => { crowdRect = null; }, { passive: true });
new ResizeObserver((es) => {
  const r = es[0].contentRect;
  if (r.width > 0 && r.height > 0) { lensW = r.width; lensH = r.height; }
}).observe(lensEl);
const filterButtons = [];
['Everyone', ...RANKS.map((r) => r.name)].forEach((label, i) => {
  const b = document.createElement('button');
  b.type = 'button'; b.setAttribute('aria-pressed', i === 0);
  const s = document.createElement('span'); s.textContent = label;
  const c = document.createElement('b'); c.textContent = '0';
  b.append(s, c); $('filter').append(b);
  filterButtons.push({ b, c });
  b.addEventListener('click', () => showTier(i - 1));
});

function seatPlan(w, topOffset) {
  const front = w >= 1000 ? [8, 5, 3, 2, 2, 2] : [5, 3, 2, 2];
  /* as many far rows as fit, so the front row and the back row share one screen */
  const room = innerHeight - 64 - topOffset - front.reduce((h, k) => h + 12 * k + 4, 0);
  const back = Math.min(56, Math.max(w >= 640 ? 26 : 56, Math.floor(room / 14))), thin = 7;
  const scales = [...front, ...Array(back).fill(1)], rows = [], seats = [];
  let y = 0;
  scales.forEach((k, r) => {
    const size = 12 * k, cols = Math.floor((w + 2) / (size + 2)), gap = (w - cols * size) / (cols - 1);
    const row = { y, k, size, pitch: size + gap, cols, seat: [] }, left = scales.length - r;
    for (let c = 0; c < cols; c++) {
      if (left <= thin && bayer(c, r) > (left - 0.5) / thin) { row.seat.push(-1); continue; }
      row.seat.push(seats.length); seats.push({ x: Math.round(c * (size + gap)), y, k, c, r });
    }
    rows.push(row); y += size + Math.max(2, Math.min(5, Math.round(gap)));
  });
  const h = y;
  for (const q of rows) q.y = h - q.y - q.size;
  for (const q of seats) q.y = h - q.y - 12 * q.k;
  return { rows, seats, h };
}
function crowdCounts() {
  const t = crowd.counts;
  filterButtons[0].c.textContent = fmt(crowd.at);
  for (let i = 0; i < 5; i++) filterButtons[i + 1].c.textContent = fmt(t[i]);
}
function cancelCrowdJobs() {
  if (crowd.job) { cancelAnimationFrame(crowd.job); crowd.job = 0; }
  if (crowd.idle && hasRIC) { cancelIdleCallback(crowd.idle); crowd.idle = 0; }
}
function crowdLayout(measuredW) {
  const w = Math.round(measuredW || carpetEl.clientWidth);
  if (!w || w === crowd.w) return;
  cancelCrowdJobs();
  if (!crowd.count) $('crowd-n').textContent = '0,000'; /* same width as the real number, so the space above is measured right */
  carpetTop = carpetEl.offsetTop;
  const { rows, seats, h } = seatPlan(w, carpetTop), count = seats.length;
  Object.assign(crowd, {
    w, h, rows, seats, count, at: 0, cursor: 0, visibleEnd: 0, done: false, has: new Map(),
    im: null, out: null, px: null, n: null, tier: null, filled: null, lit: null, bayerT: null, order: null,
    counts: [0, 0, 0, 0, 0],
  });
  crowdRect = null;
  ccv.style.width = w + 'px'; ccv.style.height = h + 'px';
  $('crowd-n').textContent = fmt(count);
  hideLens();
  if (crowd.started) crowdFill();
}
function crowdEnsureBuffers() {
  if (crowd.im) return;
  const { w, h, count, seats } = crowd;
  ccv.width = w; ccv.height = h;
  crowd.im = ccx.createImageData(w, h);
  crowd.out = new Uint32Array(crowd.im.data.buffer);
  crowd.out.fill(DARK);
  crowd.px = new Uint32Array(count * 144);
  crowd.n = new Uint32Array(count);
  crowd.tier = new Uint8Array(count);
  crowd.filled = new Uint8Array(count);
  crowd.lit = new Uint8Array(count);
  const bt = crowd.bayerT = new Float32Array(count);
  for (let i = 0; i < count; i++) bt[i] = bayer(seats[i].c, seats[i].r);
  ccx.putImageData(crowd.im, 0, 0);
}
function sit(i, on) {
  const q0 = crowd.seats[i], x = q0.x, y = q0.y, k = q0.k, out = crowd.out, w = crowd.w, o = i * 144;
  if (k === 1) {
    if (on) {
      const px = crowd.px;
      for (let r = 0; r < 12; r++) {
        const dst = (y + r) * w + x, src = o + r * 12;
        out[dst] = px[src]; out[dst + 1] = px[src + 1]; out[dst + 2] = px[src + 2]; out[dst + 3] = px[src + 3];
        out[dst + 4] = px[src + 4]; out[dst + 5] = px[src + 5]; out[dst + 6] = px[src + 6]; out[dst + 7] = px[src + 7];
        out[dst + 8] = px[src + 8]; out[dst + 9] = px[src + 9]; out[dst + 10] = px[src + 10]; out[dst + 11] = px[src + 11];
      }
    } else {
      for (let r = 0; r < 12; r++) {
        const dst = (y + r) * w + x;
        out.fill(SEAT, dst, dst + 12);
      }
    }
    return;
  }
  const size = 12 * k;
  if (!on) {
    for (let j = 0; j < size; j++) {
      const dst = (y + j) * w + x;
      out.fill(SEAT, dst, dst + size);
    }
    return;
  }
  const px = crowd.px;
  for (let r = 0; r < 12; r++) {
    const base = (y + r * k) * w + x, src = o + r * 12;
    let dst = base;
    for (let c = 0; c < 12; c++) {
      const v = px[src + c];
      for (let m = 0; m < k; m++) out[dst++] = v;
    }
    for (let m = 1; m < k; m++) out.copyWithin(base + m * w, base, base + size);
  }
}
function getCrowdRect() {
  if (!crowdRect) crowdRect = ccv.getBoundingClientRect();
  return crowdRect;
}
function buildCrowdOrder() {
  const { count, seats, h } = crowd;
  const order = new Int32Array(count);
  const rect = getCrowdRect();
  const visTop = Math.max(0, -rect.top - 120);
  const visBot = Math.min(h, innerHeight - rect.top + 120);
  let head = 0;
  for (let i = 0; i < count; i++) {
    const q = seats[i];
    if (q.y + 12 * q.k >= visTop && q.y <= visBot) order[head++] = i;
  }
  crowd.visibleEnd = head;
  for (let i = 0; i < count; i++) {
    const q = seats[i];
    if (!(q.y + 12 * q.k >= visTop && q.y <= visBot)) order[head++] = i;
  }
  crowd.order = order;
  crowd.cursor = 0;
}
function dealSeat(i) {
  const v = peekNumberFromId(i), tier = rankOf(v);
  crowd.has.set(v, i); crowd.n[i] = v; crowd.tier[i] = tier; crowd.filled[i] = 1;
  crowd.counts[tier]++;
  packPixels(v, crowd.px, i * 144);
  const on = crowd.show < 0 || tier === crowd.show;
  crowd.lit[i] = on ? 1 : 0;
  sit(i, on);
}
function crowdFill() {
  crowd.started = true;
  if (!crowd.count || crowd.done) return;
  crowdEnsureBuffers();
  if (!crowd.order) buildCrowdOrder();
  cancelCrowdJobs();
  const step = (budgetMs) => {
    const stop = performance.now() + budgetMs;
    const order = crowd.order, seats = crowd.seats;
    let minY = crowd.h, maxY = 0;
    while (crowd.cursor < crowd.count) {
      const i = order[crowd.cursor++];
      dealSeat(i);
      crowd.at++;
      const q = seats[i], top = q.y, bot = top + 12 * q.k;
      if (top < minY) minY = top;
      if (bot > maxY) maxY = bot;
      if ((crowd.at & 7) === 0 && performance.now() >= stop) break;
    }
    if (minY < maxY) ccx.putImageData(crowd.im, 0, 0, 0, minY, crowd.w, maxY - minY);
    crowdCounts();
    if (crowd.cursor < crowd.count) schedule();
    else { crowd.done = true; crowdSay(); }
  };
  const schedule = () => {
    if (crowd.cursor < crowd.visibleEnd || !hasRIC) {
      crowd.job = requestAnimationFrame(() => { crowd.job = 0; step(3.5); });
    } else {
      crowd.idle = requestIdleCallback((dl) => {
        crowd.idle = 0;
        const avail = dl.didTimeout ? 3 : Math.min(4, Math.max(1.5, dl.timeRemaining() - 1));
        step(avail);
      }, { timeout: 80 });
    }
  };
  schedule();
}
function crowdSay() {
  if (!crowd.done) return;
  $('crowd-say').textContent = `Users 0 to ${fmt(crowd.count - 1)}, front row first, dealt in your browser just now. Your first ${fmt(IDS)} users each get a face of their own.`;
  const at = crowd.has.get(N), nm = short(you.name);
  $('crowd-you').textContent = at === undefined
    ? `Looking for ${nm}? Nobody in here has that face.`
    : `Looking for ${nm}? User ${fmt(at)} has that face.`;
}
/* Switch ranks with an ordered dissolve: each seat flips when its Bayer threshold passes. */
let flip = null;
function showTier(t) {
  const prev = crowd.show; crowd.show = t;
  filterButtons.forEach(({ b }, i) => b.setAttribute('aria-pressed', i - 1 === t));
  if (!crowd.at || !crowd.im) return;
  const seats = crowd.seats, filled = crowd.filled, tier = crowd.tier, lit = crowd.lit, bt = crowd.bayerT;
  const draw = (f) => {
    let minY = crowd.h, maxY = 0;
    for (let i = 0; i < crowd.count; i++) {
      if (!filled[i]) continue;
      const s = bt[i] < f ? t : prev;
      const want = (s < 0 || tier[i] === s) ? 1 : 0;
      if (want !== lit[i]) {
        lit[i] = want;
        sit(i, want === 1);
        const q = seats[i], top = q.y, bot = top + 12 * q.k;
        if (top < minY) minY = top;
        if (bot > maxY) maxY = bot;
      }
    }
    if (minY < maxY) ccx.putImageData(crowd.im, 0, 0, 0, minY, crowd.w, maxY - minY);
  };
  if (flip) moving.delete(flip);
  if (calm.matches || !crowd.done) { draw(1); return; }
  const start = performance.now();
  flip = { step(now) { if (crowd.seats !== seats) return false; const f = Math.min(1, (now - start) / 280); draw(f); return f < 1; } };
  wake(flip);
}

const lens = new View($('lens-cv'));
let lensAt = -1;
function seatAt(x, y) {
  const row = crowd.rows.find((q) => y >= q.y && y < q.y + q.size);
  if (!row) return -1;
  const c = Math.min(row.cols - 1, Math.floor(x / row.pitch)), i = row.seat[c];
  return i === undefined || i < 0 || !crowd.filled || !crowd.filled[i] ? -1 : i;
}
function moveLens(e) {
  const r = getCrowdRect(), px = e.clientX - r.left, py = e.clientY - r.top, i = seatAt(px, py);
  if (i < 0 || (crowd.show >= 0 && crowd.tier[i] !== crowd.show)) { hideLens(); return; }
  if (i !== lensAt) {
    const q = crowd.seats[i];
    lensAt = i; lens.set(crowd.n[i]);
    lensIdEl.textContent = 'User ' + fmt(i); lensRankEl.textContent = RANKS[crowd.tier[i]].name;
    lensEl.hidden = spotEl.hidden = false;
    spotEl.style.width = spotEl.style.height = 12 * q.k + 'px';
    spotEl.style.transform = `translate(${q.x}px, ${q.y}px)`;
    if (!lensW) { lensW = lensEl.offsetWidth || 240; lensH = lensEl.offsetHeight || 258; }
  }
  const w = lensW || 240, h = lensH || 258;
  const off = Math.max(28, 6 * crowd.seats[i].k + 34);
  const lx = px + off + w > r.width ? px - off - w : px + off;
  const ly = Math.min(r.height - h - 12, Math.max(12, py - h / 2));
  lensEl.style.transform = `translate(${Math.round(Math.max(8, lx))}px, ${Math.round(ly)}px)`;
}
function hideLens() { lensAt = -1; lensEl.hidden = spotEl.hidden = true; }
ccv.addEventListener('pointermove', moveLens);
ccv.addEventListener('pointerdown', moveLens);
ccv.addEventListener('pointerleave', (e) => { if (e.pointerType === 'mouse') hideLens(); });

/* ---------- ranks ---------- */

const ODDS = RANKS.map((r) => r.chance / 1000);
/* p as "hits in a round number of names", using the smallest round number that gives at least one hit */
function odds(p, units) { const of = units.find((u) => p * u >= 0.95) || units[units.length - 1]; return { hits: Math.round(p * of), of }; }
const oddsSay = (p) => { const { hits, of } = odds(p, [100, 1000, 10000, 100000]); return `${hits} in ${fmt(of)} names`; };
{
  const { hits, of } = odds(ODDS[4], [100, 1000, 10000, 100000]);
  const words = ['No', 'One', 'Two', 'Three', 'Four', 'Five', 'Six', 'Seven', 'Eight', 'Nine', 'Ten'];
  const many = { 100: 'a hundred', 1000: 'a thousand', 10000: 'ten thousand', 100000: 'a hundred thousand' }[of];
  $('mythic-odds').textContent = `${words[hits] || fmt(hits)} ${hits === 1 ? 'name' : 'names'} in ${many} ${hits === 1 ? 'is' : 'are'}\u00A0Mythic.`;
}

/* repeatable picks (mulberry32) */
let seed = 0x5EE4;
function show(count) {
  seed = (seed + 0x6D2B79F5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) % count;
}
/* some user of this rank, and if possible not the same sort as the ones already shown */
function someone(t, avoid) {
  let n, sort, g = 0;
  do {
    do n = peekNumberFromId(show(IDS)); while (rankOf(n) !== t);
    const k = kindOf(n); sort = k.p + '/' + k.wears + '/' + k.h;
  } while (avoid && avoid.has(sort) && g++ < 12);
  if (avoid) avoid.add(sort);
  return n;
}
const GRID = [6, 4, 3, 2, 1];
let tiersInit = false;
const tiers = RANKS.map(({ name }, t) => {
  const box = document.createElement('div'); box.className = 'tier'; box.style.setProperty('--k', GRID[t]);
  const grid = document.createElement('div'); grid.className = 'tier-grid';
  const views = [];
  for (let i = 0; i < GRID[t] ** 2; i++) {
    const c = tile(), v = new View(c); views.push(v); grid.append(c);
    c.addEventListener('pointerenter', () => v.hop());
    c.addEventListener('click', () => v.duck(someone(t)));
  }
  const cap = document.createElement('div'); cap.className = 'tier-cap';
  const p = document.createElement('p'), b = document.createElement('b'), s = document.createElement('span');
  b.textContent = name; s.textContent = oddsSay(ODDS[t]); p.append(b, s);
  const again = document.createElement('button');
  again.type = 'button'; again.className = 'act icon'; again.setAttribute('aria-label', `Meet other ${name} Peeks`);
  again.innerHTML = '<svg class="i"><use href="#i-again"/></svg>';
  again.addEventListener('click', () => { ensureTiers(); const u = new Set(); views.forEach((v, i) => v.duck(someone(t, u), i * 12)); });
  cap.append(p, again); box.append(grid, cap); $('tiers').append(box);
  return { box, views };
});
function ensureTiers() {
  if (tiersInit) return;
  tiersInit = true;
  const best = peekNumber('ned s'); /* a real Mythic, big enough to fill the last box */
  tiers.forEach(({ views }, t) => {
    const used = new Set();
    views.forEach((v) => {
      const n = t === 4 && rankOf(best) === 4 ? best : someone(t, used);
      v.hide(n);
    });
  });
}
onSeen($('ranks'), ensureTiers, '400px 0px');
onSeen($('tiers'), () => { ensureTiers(); tiers.forEach(({ views }, t) => views.forEach((v, i) => v.pop(undefined, 12, t * 90 + i * (t ? 40 : 14)))); }, '-20% 0px');

/* The four parts. One plain face, and next to it one for every other choice. */
const ROLLS = [
  ['Which way in', POSES, [7904500, 319684205, 472206331, 847775200]],
  ['Wearing', WEAR, [7904500, 49119677, 543656203, 542156001, 781022117]],
  ['Head', HEADS, [7904500, 46913581, 305579620, 195750393]],
  ['Eyes', EYES, [7904500, 41030123, 847176653, 326899694, 663258571, 665999873, 313481955, 316054692, 354623523]],
];
const rollTiles = ROLLS.map(([title, list, faces]) => {
  const g = document.createElement('div'); g.className = 'roll'; g.style.setProperty('--n', faces.length);
  const h = document.createElement('h3'); h.textContent = title; g.append(h);
  const row = document.createElement('div'); row.className = 'roll-row'; g.append(row);
  const items = list.filter((x) => x.chance).map((x, i) => {
    const el = document.createElement('div'); el.className = 'opt';
    const c = tile(), v = new View(c);
    const b = document.createElement('b'), words = document.createElement('span'); words.textContent = x.name; b.append(words);
    const s = document.createElement('span'); s.textContent = `${+(x.chance / 10).toPrecision(2)}%`;
    el.append(c, b, s); row.append(el);
    return { el, v, face: faces[i] };
  });
  $('rolls').append(g);
  return items;
});
function drawRolls() {
  const mine = kindOf(N), pair = pairOf(N), hit = [mine.p, mine.w, mine.h, mine.e];
  rollTiles.forEach((items, r) => items.forEach((it, i) => {
    it.v.set(inPair(it.face, pair));
    it.el.classList.toggle('yours', i === hit[r]);
  }));
}

const rankPeek = new View($('rank-peek'));
let rankTimer = 0, rankName = '', rankGen = 0, rankIdle = 0;
function cancelRankSearch() {
  rankGen++;
  clearTimeout(rankTimer);
  if (rankIdle && hasRIC) { cancelIdleCallback(rankIdle); rankIdle = 0; }
}
function rankYou() {
  const t = rankOf(N), nm = short(you.name);
  tiers.forEach(({ box }, i) => box.classList.toggle('yours', i === t));
  $('rank-you').textContent = `${nm} is ${RANKS[t].name}. Its rare parts decide that. Change one letter and it is somebody else.`;
  cancelRankSearch();
  const gen = rankGen, snap = you.name.trim();
  rankTimer = setTimeout(() => {
    if (gen !== rankGen) return;
    /* the nearest Mythic: your name plus the smallest number that gets there, sliced to avoid long tasks */
    const [, base, mail] = snap.match(/^(.*?)(@.*)?$/s);
    const suffix = mail || '';
    let i = 1;
    const step = () => {
      if (gen !== rankGen) return;
      const stop = performance.now() + 2.5;
      while (i < 4000) {
        const s = base + i + suffix;
        if (rankOf(peekNumber(s)) === 4) {
          rankName = s; $('rank-use').hidden = false;
          rankPeek.set(peekNumber(s)); $('rank-use-say').textContent = `${short(s)} is Mythic.`;
          return;
        }
        i++;
        if ((i & 15) === 0 && performance.now() >= stop) break;
      }
      if (i < 4000) {
        if (hasRIC) rankIdle = requestIdleCallback(() => { rankIdle = 0; step(); }, { timeout: 60 });
        else rankTimer = setTimeout(step, 0);
      } else {
        rankName = ''; $('rank-use').hidden = true;
      }
    };
    step();
  }, 120);
}
$('rank-use').addEventListener('click', () => { if (rankName) { $('name').value = $('name2').value = rankName; setName(rankName, 12); } });

/* ---------- install ---------- */

const SIZES = [16, 24, 36, 48, 72, 144];
const sizeViews = SIZES.map((s) => { const c = tile(); c.style.width = c.style.height = s + 'px'; $('sizes').append(c); return new View(c); });

let tab = 'cargo';
/* These follow the package READMEs and run as they are. */
function source() {
  const q = JSON.stringify(you.name.trim()), sq = "'" + q.slice(1, -1).replace(/\\"/g, '"').replace(/'/g, "\\'") + "'", n = N, has = pairsOf(n), p = has.includes(you.pair) ? you.pair : null;
  const rank = RANKS[rankOf(n)].name, other = has[(has.indexOf(pairOf(n)) + 1) % has.length];
  if (tab === 'cargo') return `use peeks::{Peek, Svg};

// Every user id gets a face of its own.
let peek = Peek::from_id(42);
let svg = peek.svg(Svg { size: Some(48), title: None });

// Or start from a name or an email.
let peek = Peek::of(${q})${p === null ? '' : `.with_pair(${p}).unwrap()`};
assert_eq!(peek.number(), ${n}); // ${rank}

// The same face in other colours.
let other = peek.with_pair(${other}).unwrap();`;
  if (tab === 'npm') return `import {
  peekNumber, peekNumberFromId, peekSvg, withPair,
} from '@worldssmalleststudio/peeks';

// Every user id gets a face of its own.
const svg = peekSvg(peekNumberFromId(42), { size: 48 });

// Or start from a name or an email.
const number = ${p === null ? `peekNumber(${sq})` : `withPair(peekNumber(${sq}), ${p})`}; // ${n}, ${rank}

// The same face in other colours.
const other = withPair(number, ${other});`;
  return `from peeks import Peek

# Every user id gets a face of its own.
svg = Peek.from_id(42).svg(size=48)

# Or start from a name or an email.
peek = Peek.of(${q})${p === null ? '' : `.with_pair(${p})`}
peek.number  # ${n}, ${rank}

# The same face in other colours.
other = peek.with_pair(${other})`;
}
function code() { $('cmd').textContent = INSTALL[tab]; paintCode($('src'), source()); }
const tabs = [...document.querySelectorAll('[role=tab]')];
function openTab(b) {
  tab = b.dataset.tab;
  for (const x of tabs) { const on = x === b; x.setAttribute('aria-selected', on); x.tabIndex = on ? 0 : -1; }
  $('panel').setAttribute('aria-labelledby', b.id);
  code();
}
tabs.forEach((b, i) => {
  b.addEventListener('click', () => openTab(b));
  b.addEventListener('keydown', (e) => {
    const d = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (d) { e.preventDefault(); const x = tabs[(i + d + tabs.length) % tabs.length]; x.focus(); openTab(x); }
  });
});

/* ---------- save, copy, share ---------- */

function bigCanvas(n, px) {
  const c = document.createElement('canvas'), size = c.width = c.height = 12 * px;
  c.getContext('2d').putImageData(new ImageData(peekPixels(n, size), size), 0, 0);
  return c;
}
const hashFor = () => '#' + new URLSearchParams(you.pair === null ? { n: you.name.trim() } : { n: you.name.trim(), c: you.pair });
$('copy-svg').addEventListener('click', () => { flushInputNow(); copy($('copy-svg'), peekSvg(N, { size: 96 })); });
$('copy-link').addEventListener('click', () => { flushInputNow(); copy($('copy-link'), location.href.split('#')[0] + hashFor()); });
$('copy-cmd').addEventListener('click', () => copy($('copy-cmd'), INSTALL[tab]));
$('copy-src').addEventListener('click', () => { flushInputNow(); copy($('copy-src'), source()); });
$('save').addEventListener('click', () => {
  flushInputNow();
  bigCanvas(N, 100).toBlob((blob) => {
    const a = document.createElement('a'); a.href = URL.createObjectURL(blob);
    a.download = `peek-${you.name.trim().replace(/[^\p{L}\p{N}._-]+/gu, '-').slice(0, 40) || 'me'}.png`;
    a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 4000);
  });
  if (!you.empty) stage.hop();
});
$('stage').addEventListener('click', () => { flushInputNow(); if (!you.empty) stage.duck(N); });

/* ---------- putting a name on the page ---------- */

let ranksNear = false, ranksDirty = true;
let installNear = false, installDirty = true;
new IntersectionObserver((es) => {
  ranksNear = es[0].isIntersecting;
  if (ranksNear && ranksDirty) { ranksDirty = false; drawRolls(); rankYou(); }
}, { rootMargin: '300px 0px' }).observe($('ranks'));
new IntersectionObserver((es) => {
  installNear = es[0].isIntersecting;
  if (installNear && installDirty) { installDirty = false; code(); sizeViews.forEach((v) => v.set(N)); }
}, { rootMargin: '300px 0px' }).observe($('install'));

let settle = 0;
function everythingElse() {
  readout(); markWall(); crowdSay();
  if (ranksNear) { ranksDirty = false; drawRolls(); rankYou(); } else { ranksDirty = true; cancelRankSearch(); }
  if (installNear) { installDirty = false; code(); sizeViews.forEach((v) => v.set(N)); } else installDirty = true;
  clearTimeout(settle);
  settle = setTimeout(() => {
    $('favicon').href = bigCanvas(N, 4).toDataURL();
    if (you.touched && !you.empty) history.replaceState(null, '', hashFor());
  }, 350);
}
function setName(raw, from = 5) {
  you.touched = true;
  you.empty = !raw.trim();
  if (you.empty) { stage.duck(null); logo.duck(null); barPeek.duck(null); readout(); return; }
  you.name = raw; you.pair = null; N = numberOf();
  stage.pop(N, from); logo.pop(N, 5); barPeek.pop(N, 5);
  if (wallSeen) {
    if (wallNear) drawWall('type');
    else wallDirty = true;
  }
  everythingElse();
}
let inputRaf = 0, pendingRaw = null;
function flushInput() {
  inputRaf = 0;
  if (pendingRaw === null) return;
  const raw = pendingRaw; pendingRaw = null;
  setName(raw);
}
function flushInputNow() {
  if (inputRaf) { cancelAnimationFrame(inputRaf); flushInput(); }
}
for (const [a, b] of [['name', 'name2'], ['name2', 'name']]) $(a).addEventListener('input', () => {
  const val = $(a).value;
  $(b).value = val;
  pendingRaw = val;
  if (!inputRaf) inputRaf = requestAnimationFrame(flushInput);
});

function fromHash() {
  const q = new URLSearchParams(location.hash.slice(1)), n = q.get('n'), c = q.get('c');
  if (!n || !n.trim()) return false;
  you.name = n.slice(0, 80); you.empty = false; you.touched = true;
  you.pair = c !== null && /^\d+$/.test(c) && pairsOf(peekNumber(you.name)).includes(+c) ? +c : null;
  N = numberOf();
  return true;
}
addEventListener('hashchange', () => { if (fromHash()) { $('name').value = $('name2').value = you.name; stage.pop(N, 12); logo.set(N); barPeek.set(N); if (wallSeen) { if (wallNear) drawWall('still'); else wallDirty = true; } everythingElse(); } });

/* ---------- start ---------- */

fromHash();
$('name').value = $('name2').value = you.name;
$('total').textContent = fmt(PEEK_COUNT); $('pairs').textContent = PAIRS.length; $('faces').textContent = fmt(FACES); $('dark').textContent = PAIRS.length - LIGHT;
logo.set(N); barPeek.set(N); stage.hide(N);
stage.pop(N, 12, 120, 620);
everythingElse();
onSeen($('wall'), () => { wallSeen = true; drawWall('wave'); }, '-15% 0px');
/* the crowd fits itself under its headline, so wait for the real font before measuring */
document.fonts.ready.then(() => {
  crowdLayout();
  onSeen($('crowd'), crowdFill, '30% 0px');
  new ResizeObserver((es) => { crowdLayout(es[0].contentRect.width); }).observe(carpetEl);
});
let sized = 0;
addEventListener('resize', () => {
  crowdRect = null; lensW = lensH = 0;
  clearTimeout(sized);
  sized = setTimeout(() => { footRow(); lines.forEach((watch) => watch()); }, 160);
}, { passive: true });
/* Which of these are behind a line `y` pixels down the screen? */
const lines = [];
function behind(y, els, say) {
  const on = new Set();
  let io;
  const watch = () => {
    if (io) io.disconnect();
    const yv = y();
    io = new IntersectionObserver((es) => { for (const e of es) on[e.isIntersecting ? 'add' : 'delete'](e.target); say(on); }, { rootMargin: `${-yv}px 0px ${yv + 1 - innerHeight}px 0px` });
    els.forEach((el) => io.observe(el));
  };
  lines.push(watch); watch();
}
/* The bar is smoked glass over the dark sections. On a wide screen the code panel only fills half, so it stays light there. */
const stacked = matchMedia('(max-width: 900px)'), panel = document.querySelector('.code'), field = $('name').parentElement, nav = document.querySelector('.nav');
behind(() => 32, [$('crowd'), panel, document.querySelector('.foot')], (on) => barEl.classList.toggle('smoke', [...on].some((el) => el !== panel || stacked.matches)));
/* The bar arrives once the page's own nav has gone, so it slides over the portrait. On a phone it waits for the name field too. */
const gone = new Set();
const leaving = new IntersectionObserver((es) => {
  for (const e of es) gone[!e.isIntersecting && e.boundingClientRect.top < 64 ? 'add' : 'delete'](e.target);
  const past = gone.has(stacked.matches ? field : nav);
  barEl.classList.toggle('on', past); barEl.inert = !past;
});
leaving.observe(nav); leaving.observe(field);
/* The rank filter turns to glass once the crowd slides under it. */
behind(() => 63 + filterH, [carpetEl], (on) => filterEl.classList.toggle('stuck', on.size > 0));
new ResizeObserver((es) => {
  const h = Math.round(es[0].borderBoxSize?.[0]?.blockSize || filterEl.offsetHeight);
  if (h && h !== filterH) { filterH = h; lines.forEach((watch) => watch()); }
}).observe(filterEl);

/* the last row: everyone looks over the bottom of the page */
const FOOT = ['rachel', 'luna', 'finn', 'zoe', 'casey', 'vivian', 'marco', 'fern', 'adrian', 'clara', 'amir', 'marta', 'boris', 'lola', 'nate', 'elena', 'quinn', 'jamie', 'silas', 'chris'].filter((s) => kindOf(peekNumber(s)).p === 0);
let footViews = [], footSeen = false;
function footRow() {
  const cols = innerWidth >= 1500 ? 20 : innerWidth >= 1000 ? 14 : innerWidth >= 640 ? 10 : 6;
  if (footViews.length === cols) return;
  $('foot-row').textContent = ''; $('foot-row').style.setProperty('--cols', cols);
  footViews = FOOT.slice(0, cols).map((name) => {
    const c = tile(), v = new View(c), n = peekNumber(name); if (footSeen) v.set(n); else v.hide(n);
    c.addEventListener('pointerenter', () => v.hop()); c.addEventListener('click', () => v.duck(peekNumberFromId(show(IDS))));
    $('foot-row').append(c); return v;
  });
}
footRow();
onSeen($('foot-row'), () => { footSeen = true; footViews.forEach((v, i) => v.pop(undefined, 12, 100 + ((i * 7) % footViews.length) * 55)); }, '-4% 0px');

/* for tests: read only */
window.peeksSite = { get n() { return N; }, get moving() { return moving.size; }, crowd, queue };
})();
