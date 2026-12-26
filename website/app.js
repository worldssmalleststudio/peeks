/* Peeks site. Every face, number, rank and colour comes from the real npm package, in peeks.bundle.js (loaded before this file). */
(() => {
'use strict';
const { PAIRS, PEEK_COUNT, RANKS, POSES, WEAR, HEADS, EYES, pairOf, partsOf, peekNumber, peekNumberFromId, peekPixels, peekSvg, rankOf, wears, withPair } = Peeks;
const { View, calm, copy, moving, onSeen, paintCode, rgba, sample, tile, wake } = PeeksKit;
const LIGHT = PAIRS.filter((p) => !p.dark).length, FACES = PEEK_COUNT / PAIRS.length;
/* the parts of a Peek as positions: p way in, w wearing, h head, e eyes */
const kindOf = (n) => { const q = partsOf(n); return { p: POSES.indexOf(q.pose), w: WEAR.indexOf(q.wear), h: HEADS.indexOf(q.head), e: EYES.indexOf(q.eyes), wears: wears(n) }; };
const $ = (id) => document.getElementById(id);
const fmt = (n) => n.toLocaleString('en-US');

/* ---------- dither ---------- */

/* Order-preserving Bayer matrix, used for every dithered edge. */
const BAYER = [0, 32, 8, 40, 2, 34, 10, 42, 48, 16, 56, 24, 50, 18, 58, 26, 12, 44, 4, 36, 14, 46, 6, 38, 60, 28, 52, 20, 62, 30, 54, 22, 3, 35, 11, 43, 1, 33, 9, 41, 51, 19, 59, 27, 49, 17, 57, 25, 15, 47, 7, 39, 13, 45, 5, 37, 63, 31, 55, 23, 61, 29, 53, 21];
const bayer = (x, y) => (BAYER[(y & 7) * 8 + (x & 7)] + 0.5) / 64;

/* ---------- state ---------- */

const you = { name: 'sunil@example.com', pair: null, empty: false };
const numberOf = () => { const n = peekNumber(you.name); return you.pair === null ? n : withPair(n, you.pair); };
let N = peekNumber(you.name);
const short = (s, max = 26) => { const t = s.trim(), c = [...t]; return c.length > max ? c.slice(0, max - 1).join('') + '\u2026' : t; };

const WEAR_SAY = { crown: 'a crown', wizard: 'a wizard hat', halo: 'a halo', flames: 'flames for hair', ninja: 'a ninja mask', shades: 'shades', bow: 'a bow', flower: 'a flower', sprout: 'a sprout', beanie: 'a beanie', headband: 'a headband' };
function why(n) {
  const k = kindOf(n);
  const bits = [['Facing front', 'Turned sideways', 'Hanging upside down', 'Stepping in from the side'][k.p]];
  if (k.w) bits.push('wearing ' + (WEAR_SAY[k.wears] || k.wears));
  if (k.h) bits.push('ears or a tuft'); else if (!k.w) bits.push('plain hair');
  bits.push(k.wears === 'shades' ? 'eyes hidden' : k.e ? 'one eye winking' : 'both eyes open');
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

const OTHERS = ['thomas', 'rachel', 'emeka', 'zoe', 'hamza', 'priya', 'juan', 'meg'];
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

const wall = [];
PAIRS.forEach(({ hair, face }, i) => {
  const b = document.createElement('button');
  b.type = 'button'; b.className = 'swatch'; b.setAttribute('role', 'radio'); b.tabIndex = -1;
  b.setAttribute('aria-label', `Hair ${hair}, face ${face}`);
  const c = tile(), v = new View(c);
  b.append(c); $('wall').append(b);
  wall.push({ b, v });
  b.addEventListener('pointerenter', () => v.hop());
  b.addEventListener('click', () => pickPair(i));
});
$('wall').addEventListener('keydown', (e) => {
  const i = wall.findIndex((w) => w.b === document.activeElement);
  if (i < 0) return;
  const cols = getComputedStyle($('wall')).gridTemplateColumns.split(' ').length;
  const d = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: cols, ArrowUp: -cols }[e.key];
  if (!d) return;
  e.preventDefault();
  const j = Math.min(PAIRS.length - 1, Math.max(0, i + d));
  wall[j].b.focus(); pickPair(j);
});

function pickPair(i) {
  you.pair = i; N = numberOf();
  stage.pop(N, 3); logo.set(N); barPeek.pop(N, 4); wall[i].v.hop();
  everythingElse();
}

function drawWall(mode) {
  const mine = pairOf(N), cols = getComputedStyle($('wall')).gridTemplateColumns.split(' ').length || 19;
  wall.forEach((w, i) => {
    const n = withPair(N, i);
    if (mode === 'wave' || mode === 'type') {
      const d = Math.hypot(i % cols - mine % cols, Math.floor(i / cols) - Math.floor(mine / cols));
      w.v.pop(n, mode === 'wave' ? 12 : 3, d * (mode === 'wave' ? 34 : 9));
    } else w.v.set(n);
  });
  markWall();
}
function markWall() {
  const mine = pairOf(N);
  wall.forEach((w, i) => { const on = i === mine; w.b.setAttribute('aria-checked', on); w.b.tabIndex = on ? 0 : -1; });
}

let wallSeen = false, wallNear = false;
new IntersectionObserver((es) => { wallNear = es[0].isIntersecting; }).observe($('wall'));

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
const LITTLE = new Uint8Array(new Uint32Array([1]).buffer)[0] === 1;
const hasRIC = typeof requestIdleCallback === 'function';
const crowd = { w: 0, h: 0, rows: [], seats: [], count: 0, at: 0, has: new Map(), done: false, started: false, show: -1, job: 0, idle: 0, counts: [0, 0, 0, 0, 0] };
const ccv = $('crowd-cv'), ccx = ccv.getContext('2d', { alpha: false });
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

function seatPlan(w) {
  const front = w >= 1000 ? [8, 5, 3, 2, 2, 2] : [5, 3, 2, 2];
  /* as many far rows as fit, so the front row and the back row share one screen */
  const room = innerHeight - 64 - $('carpet').offsetTop - front.reduce((h, k) => h + 12 * k + 4, 0);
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
function crowdLayout() {
  const w = $('carpet').clientWidth;
  if (w === crowd.w) return;
  cancelCrowdJobs();
  if (!crowd.count) $('crowd-n').textContent = '0,000'; /* same width as the real number, so the space above is measured right */
  const { rows, seats, h } = seatPlan(w), count = seats.length;
  Object.assign(crowd, {
    w, h, rows, seats, count, at: 0, cursor: 0, visibleEnd: 0, done: false, has: new Map(),
    im: null, out: null, px: null, n: null, tier: null, filled: null, lit: null, bayerT: null, order: null,
    counts: [0, 0, 0, 0, 0],
  });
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
function buildCrowdOrder() {
  const { count, seats, h } = crowd;
  const order = new Int32Array(count);
  const rect = ccv.getBoundingClientRect();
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
  const raw = peekPixels(v), px = crowd.px, o = i * 144;
  if (LITTLE) {
    for (let p = 0, q = 0; p < 144; p++, q += 4) px[o + p] = (0xFF000000 | (raw[q + 2] << 16) | (raw[q + 1] << 8) | raw[q]) >>> 0;
  } else {
    for (let p = 0, q = 0; p < 144; p++, q += 4) px[o + p] = ((raw[q] << 24) | (raw[q + 1] << 16) | (raw[q + 2] << 8) | 0xFF) >>> 0;
  }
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
/* ids that count up never share a Peek until the first rank is full */
const ID_ROOM = Math.floor(Math.min(...RANKS.map((r) => r.room / r.chance)) / 100) * 100000;
function crowdSay() {
  if (!crowd.done) return;
  $('crowd-say').textContent = `Users 0 to ${fmt(crowd.count - 1)}, front row first, dealt in your browser just now. Your first ${fmt(ID_ROOM)} users each get a face of their own.`;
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
  const r = ccv.getBoundingClientRect(), box = $('carpet').getBoundingClientRect(), i = seatAt(e.clientX - r.left, e.clientY - r.top);
  if (i < 0 || (crowd.show >= 0 && crowd.tier[i] !== crowd.show)) { hideLens(); return; }
  if (i !== lensAt) {
    const q = crowd.seats[i];
    lensAt = i; lens.set(crowd.n[i]);
    $('lens-id').textContent = 'User ' + fmt(i); $('lens-rank').textContent = RANKS[crowd.tier[i]].name;
    $('lens').hidden = $('spot').hidden = false;
    $('spot').style.width = $('spot').style.height = 12 * q.k + 'px';
    $('spot').style.transform = `translate(${q.x}px, ${q.y}px)`;
  }
  const w = $('lens').offsetWidth, h = $('lens').offsetHeight, px = e.clientX - box.left, py = e.clientY - box.top;
  const off = Math.max(28, 6 * crowd.seats[i].k + 34);
  const lx = px + off + w > box.width ? px - off - w : px + off;
  const ly = Math.min(box.height - h - 12, Math.max(12, py - h / 2));
  $('lens').style.transform = `translate(${Math.round(Math.max(8, lx))}px, ${Math.round(ly)}px)`;
}
function hideLens() { lensAt = -1; $('lens').hidden = $('spot').hidden = true; }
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
    do n = peekNumberFromId(show(ID_ROOM)); while (rankOf(n) !== t);
    const k = kindOf(n); sort = k.p + '/' + k.wears + '/' + k.h;
  } while (avoid && avoid.has(sort) && g++ < 12);
  if (avoid) avoid.add(sort);
  return n;
}
const GRID = [6, 4, 3, 2, 1];
const tiers = RANKS.map(({ name }, t) => {
  const box = document.createElement('div'); box.className = 'tier'; box.style.setProperty('--k', GRID[t]);
  const grid = document.createElement('div'); grid.className = 'tier-grid';
  const views = [], used = new Set();
  for (let i = 0; i < GRID[t] ** 2; i++) {
    const c = tile(), v = new View(c); views.push(v); grid.append(c);
    let n = someone(t, used);
    if (t === 4 && rankOf(peekNumber('user10605')) === 4) n = peekNumber('user10605');
    v.hide(n);
    c.addEventListener('pointerenter', () => v.hop());
    c.addEventListener('click', () => v.duck(someone(t)));
  }
  const cap = document.createElement('div'); cap.className = 'tier-cap';
  const p = document.createElement('p'), b = document.createElement('b'), s = document.createElement('span');
  b.textContent = name; s.textContent = oddsSay(ODDS[t]); p.append(b, s);
  const again = document.createElement('button');
  again.type = 'button'; again.className = 'act icon'; again.setAttribute('aria-label', `Meet other ${name} Peeks`);
  again.innerHTML = '<svg class="i"><use href="#i-again"/></svg>';
  again.addEventListener('click', () => { const u = new Set(); views.forEach((v, i) => v.duck(someone(t, u), i * 12)); });
  cap.append(p, again); box.append(grid, cap); $('tiers').append(box);
  return { box, views };
});
onSeen($('tiers'), () => tiers.forEach(({ views }, t) => views.forEach((v, i) => v.pop(undefined, 12, t * 90 + i * (t ? 40 : 14)))), '-20% 0px');

/* Four rolls. One plain face, with one thing changed at a time. The numbers are faces, which never change within a scheme. */
const ROLLS = [
  ['Which way in', POSES, [31, 29523, 70617, 91157]],
  ['Wearing', WEAR, [31, 16609, 23359]],
  ['Head', HEADS, [31, 8976]],
  ['Eyes', EYES, [31, 7001]],
];
const rollTiles = ROLLS.map(([title, list, faces]) => {
  const g = document.createElement('div'); g.className = 'roll'; g.style.setProperty('--n', list.length);
  const h = document.createElement('h3'); h.textContent = title; g.append(h);
  const row = document.createElement('div'); row.className = 'roll-row'; g.append(row);
  const items = list.map((x, i) => {
    const el = document.createElement('div'); el.className = 'opt';
    const c = tile(), v = new View(c);
    const b = document.createElement('b'); b.textContent = x.name;
    const s = document.createElement('span'); s.textContent = `${x.chance / 10}%`;
    el.append(c, b, s); row.append(el);
    return { el, v, face: faces[i] };
  });
  $('rolls').append(g);
  return items;
});
function drawRolls() {
  const mine = kindOf(N), pair = pairOf(N), hit = [mine.p, mine.w, mine.h, mine.e];
  rollTiles.forEach((items, r) => items.forEach((it, i) => {
    it.v.set(withPair(it.face, pair));
    it.el.classList.toggle('yours', i === hit[r]);
  }));
}

const rankPeek = new View($('rank-peek'));
let rankTimer = 0, rankName = '';
function rankYou() {
  const t = rankOf(N), nm = short(you.name);
  tiers.forEach(({ box }, i) => box.classList.toggle('yours', i === t));
  $('rank-you').textContent = `${nm} is ${RANKS[t].name}. Four rolls decide it, and the unlikely ones add up. Change one letter and all four roll again.`;
  clearTimeout(rankTimer);
  rankTimer = setTimeout(() => {
    /* the nearest Mythic: your name plus the smallest number that gets there */
    const [, base, mail] = you.name.trim().match(/^(.*?)(@.*)?$/s);
    let found = '';
    for (let i = 1; i < 4000 && !found; i++) { const s = base + i + (mail || ''); if (rankOf(peekNumber(s)) === 4) found = s; }
    rankName = found; $('rank-use').hidden = !found;
    if (found) { rankPeek.set(peekNumber(found)); $('rank-use-say').textContent = `${short(found)} is Mythic.`; }
  }, 120);
}
$('rank-use').addEventListener('click', () => { if (rankName) { $('name').value = $('name2').value = rankName; setName(rankName, 12); } });

/* ---------- install ---------- */

const SIZES = [16, 24, 36, 48, 72, 144];
const sizeViews = SIZES.map((s) => { const c = tile(); c.style.width = c.style.height = s + 'px'; $('sizes').append(c); return new View(c); });

let tab = 'cargo';
const CMD = { cargo: 'cargo add peeks', npm: 'npm install peeks', pip: 'pip install peeks' };
/* These follow the package READMEs and run as they are. */
function source() {
  const q = JSON.stringify(you.name.trim()), sq = "'" + q.slice(1, -1).replace(/\\"/g, '"').replace(/'/g, "\\'") + "'", p = you.pair, n = N;
  const rank = RANKS[rankOf(n)].name, other = (pairOf(n) + 1) % PAIRS.length;
  if (tab === 'cargo') return `use peeks::{Peek, Svg};

// Every user id gets a face of its own.
let peek = Peek::from_id(42);
let svg = peek.svg(Svg { size: Some(48), title: None });

// Or start from a name or an email.
let peek = Peek::of(${q})${p === null ? '' : `.with_pair(${p}).unwrap()`};
assert_eq!(peek.number(), ${n}); // ${rank}

// The same face in other colours.
let other = peek.with_pair(${other}).unwrap();`;
  if (tab === 'npm') return `import { peekNumber, peekNumberFromId, peekSvg, withPair } from 'peeks';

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
function code() { $('cmd').textContent = CMD[tab]; paintCode($('src'), source()); }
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
$('copy-svg').addEventListener('click', () => copy($('copy-svg'), peekSvg(N, { size: 96 })));
$('copy-link').addEventListener('click', () => copy($('copy-link'), location.href.split('#')[0] + hashFor()));
$('copy-cmd').addEventListener('click', () => copy($('copy-cmd'), CMD[tab]));
$('copy-src').addEventListener('click', () => copy($('copy-src'), source()));
$('save').addEventListener('click', () => {
  bigCanvas(N, 100).toBlob((blob) => {
    const a = document.createElement('a'); a.href = URL.createObjectURL(blob);
    a.download = `peek-${you.name.trim().replace(/[^\p{L}\p{N}._-]+/gu, '-').slice(0, 40) || 'me'}.png`;
    a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 4000);
  });
  if (!you.empty) stage.hop();
});
$('stage').addEventListener('click', () => { if (!you.empty) stage.duck(N); });

/* ---------- putting a name on the page ---------- */

let settle = 0;
function everythingElse() {
  readout(); markWall(); drawRolls(); rankYou(); crowdSay(); code();
  sizeViews.forEach((v) => v.set(N));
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
  if (wallSeen) drawWall(wallNear ? 'type' : 'still');
  everythingElse();
}
for (const [a, b] of [['name', 'name2'], ['name2', 'name']]) $(a).addEventListener('input', () => { $(b).value = $(a).value; setName($(a).value); });

function fromHash() {
  const q = new URLSearchParams(location.hash.slice(1)), n = q.get('n'), c = q.get('c');
  if (!n || !n.trim()) return false;
  you.name = n.slice(0, 80); you.empty = false; you.touched = true;
  you.pair = c !== null && /^\d+$/.test(c) && +c < PAIRS.length ? +c : null;
  N = numberOf();
  return true;
}
addEventListener('hashchange', () => { if (fromHash()) { $('name').value = $('name2').value = you.name; stage.pop(N, 12); logo.set(N); barPeek.set(N); if (wallSeen) drawWall('still'); everythingElse(); } });

/* ---------- start ---------- */

fromHash();
$('name').value = $('name2').value = you.name;
$('total').textContent = fmt(PEEK_COUNT); $('pairs').textContent = PAIRS.length; $('dark').textContent = PAIRS.length - LIGHT;
logo.set(N); barPeek.set(N); stage.hide(N);
stage.pop(N, 12, 120, 620);
wall.forEach((w, i) => w.v.hide(withPair(N, i)));
everythingElse();
onSeen($('wall'), () => { wallSeen = true; drawWall('wave'); }, '-15% 0px');
/* the crowd fits itself under its headline, so wait for the real font before measuring */
document.fonts.ready.then(() => { crowdLayout(); onSeen($('crowd'), crowdFill, '30% 0px'); });
let sized = 0;
addEventListener('resize', () => { clearTimeout(sized); sized = setTimeout(() => { crowdLayout(); footRow(); lines.forEach((watch) => watch()); }, 160); });
/* Which of these are behind a line `y` pixels down the screen? */
const lines = [];
function behind(y, els, say) {
  const on = new Set();
  let io;
  const watch = () => {
    if (io) io.disconnect();
    io = new IntersectionObserver((es) => { for (const e of es) on[e.isIntersecting ? 'add' : 'delete'](e.target); say(on); }, { rootMargin: `${-y()}px 0px ${y() + 1 - innerHeight}px 0px` });
    els.forEach((el) => io.observe(el));
  };
  lines.push(watch); watch();
}
/* The bar is smoked glass over the dark sections. On a wide screen the code panel only fills half, so it stays light there. */
const stacked = matchMedia('(max-width: 900px)'), panel = document.querySelector('.code'), field = $('name').parentElement, nav = document.querySelector('.nav');
behind(() => 32, [$('crowd'), panel, document.querySelector('.foot')], (on) => $('bar').classList.toggle('smoke', [...on].some((el) => el !== panel || stacked.matches)));
/* The bar arrives once the page's own nav has gone, so it slides over the portrait. On a phone it waits for the name field too. */
const gone = new Set();
const leaving = new IntersectionObserver((es) => {
  for (const e of es) gone[!e.isIntersecting && e.boundingClientRect.top < 64 ? 'add' : 'delete'](e.target);
  const past = gone.has(stacked.matches ? field : nav);
  $('bar').classList.toggle('on', past); $('bar').inert = !past;
});
leaving.observe(nav); leaving.observe(field);
/* The rank filter turns to glass once the crowd slides under it. */
behind(() => 63 + $('filter').offsetHeight, [$('carpet')], (on) => $('filter').classList.toggle('stuck', on.size > 0));

/* the last row: everyone looks over the bottom of the page */
const FOOT = ['thomas', 'nolan', 'rachel', 'lucy', 'emeka', 'priya', 'juan', 'june', 'brooks', 'sunil', 'leo', 'jamie', 'meg', 'paul', 'felix', 'david', 'vera', 'omar', 'celine', 'may'].filter((s) => kindOf(peekNumber(s)).p === 0);
let footViews = [], footSeen = false;
function footRow() {
  const cols = innerWidth >= 1500 ? 20 : innerWidth >= 1000 ? 14 : innerWidth >= 640 ? 10 : 6;
  if (footViews.length === cols) return;
  $('foot-row').textContent = ''; $('foot-row').style.setProperty('--cols', cols);
  footViews = FOOT.slice(0, cols).map((name) => {
    const c = tile(), v = new View(c), n = peekNumber(name); if (footSeen) v.set(n); else v.hide(n);
    c.addEventListener('pointerenter', () => v.hop()); c.addEventListener('click', () => v.duck(peekNumberFromId(show(ID_ROOM))));
    $('foot-row').append(c); return v;
  });
}
footRow();
onSeen($('foot-row'), () => { footSeen = true; footViews.forEach((v, i) => v.pop(undefined, 12, 100 + ((i * 7) % footViews.length) * 55)); }, '-4% 0px');

/* for tests: read only */
window.peeksSite = { get n() { return N; }, get moving() { return moving.size; }, crowd, queue };
})();
