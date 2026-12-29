import {
  PAIRS, PEEK_COUNT, pairOf, pairsOf, peekDataUrl, peekNumber, peekPixels, peekSvg, withPair,
} from '@worldssmalleststudio/peeks';

const $ = (id) => document.getElementById(id);
const say = (n) => n.toLocaleString('en');

// Words for the colours, so the choices can be read out. In the order the pairs are listed.
const WORDS = {
  ff8468: 'coral', e5492f: 'red', b3300c: 'rust', '824b27': 'brown', '5e3524': 'dark brown', d98a00: 'amber', '58751d': 'olive',
  '1f5b49': 'forest', '1f7d5c': 'green', '0f7c78': 'teal', '2f62d6': 'blue', '1e294d': 'navy', '1e497a': 'denim', '5a40ec': 'violet',
  '4c3073': 'plum', e52561: 'raspberry', '2b2f3a': 'charcoal', f0588e: 'pink', '8a2b48': 'wine', a229ab: 'magenta', '3b3fa8': 'indigo',
  '1b8fa8': 'cyan', '3e8e41': 'grass', '5a6472': 'slate', b8336a: 'berry', '14505c': 'deep teal', c81e33: 'crimson', '86101f': 'dark red',
  '5a0f3c': 'burgundy', '7d1a78': 'deep magenta', d130ae: 'hot pink', '691da7': 'purple', '9b45e4': 'bright purple', '1c1a85': 'royal blue',
  '0a6a9c': 'ocean blue', '054c1e': 'dark green', '2e6b30': 'leaf green', '381046': 'aubergine',
  fff4e5: 'cream', ffd8cc: 'peach', fec69d: 'tan', ffe9a8: 'butter', c2edcb: 'mint', bdefea: 'aqua', c2daff: 'sky', dcd3ff: 'lilac',
  ffd3e0: 'rose', e6f4b4: 'lime', fff06a: 'lemon', '99dbfe': 'azure', f2bcff: 'orchid', f0f6ff: 'ice',
  // The ones that only dark faces have.
  c3ddff: 'sky', c4f0d6: 'mint', ded3ff: 'lilac', ffdac6: 'peach', ffd25e: 'yellow', ffa6c9: 'light pink', ffcb47: 'gold', cdbbff: 'lavender',
  db3f6e: 'raspberry', '6c44cc': 'violet', c9522f: 'rust', '7e4828': 'brown', '212c4f': 'navy', '4c2f70': 'plum',
};
const word = (css) => WORDS[css.slice(1)] ?? css;

// 4 by 5 letters and 3 by 5 digits, for the name of the page and the big number.
const GLYPHS = {
  P: '####/#..#/####/#.../#...', E: '####/#.../###./#.../####', K: '#..#/#.#./##../#.#./#..#', S: '####/#.../####/...#/####',
  0: '###/#.#/#.#/#.#/###', 1: '##./.#./.#./.#./###', 2: '###/..#/###/#../###', 3: '###/..#/###/..#/###', 4: '#.#/#.#/###/..#/..#',
  5: '###/#../###/..#/###', 6: '###/#../###/#.#/###', 7: '###/..#/..#/..#/..#', 8: '###/#.#/###/#.#/###', 9: '###/#.#/###/..#/###',
  ',': '../../../.#/#.',
};
function pixelText(text) {
  let x = 0;
  let d = '';
  for (const letter of text) {
    const rows = GLYPHS[letter].split('/');
    rows.forEach((row, y) => [...row].forEach((c, i) => c === '#' && (d += `M${x + i} ${y}h1v1h-1z`)));
    x += rows[0].length + 1;
  }
  return `<svg viewBox="0 0 ${x - 1} 5" role="img" shape-rendering="crispEdges"><title>${text}</title><path fill="currentColor" d="${d}"/></svg>`;
}

let number = 0;

/** Shows a Peek everywhere. `sameFace` skips redrawing the colour choices. */
function show(n, { sameFace = false, enter = false } = {}) {
  number = n;
  const { hair } = PAIRS[pairOf(n)];
  const big = $('big');
  big.innerHTML = peekSvg(n, { title: `Peek ${say(n)}` });
  big.style.background = hair;
  big.classList.toggle('in', enter);
  $('no').innerHTML = pixelText(say(n));
  document.querySelector('meta[name=theme-color]').content = hair;
  document.querySelector('link[rel=icon]').href = peekDataUrl(n);
  for (const image of $('sizes').querySelectorAll('img')) image.src = peekDataUrl(n);
  const choices = $('colours').children;
  if (!sameFace) {
    // A hood or a ghost has no dark face.
    const pairs = new Set(pairsOf(n));
    [...choices].forEach((choice, i) => {
      choice.hidden = !pairs.has(i);
      if (pairs.has(i)) choice.lastChild.innerHTML = peekSvg(withPair(n, i));
    });
  }
  choices[pairOf(n)].firstChild.checked = true;
}

let saying;
function announce() {
  clearTimeout(saying);
  saying = setTimeout(() => ($('said').textContent = `Peek ${say(number)}`), 700);
}

$('mark').innerHTML = pixelText('PEEKS');
$('of').textContent = `1 of ${say(PEEK_COUNT)}`;

for (const [size, corner, label] of [
  [96, 0, 'Square'], [96, 22, 'Rounded'], [96, 50, 'Circle'], [64, 50, '64'], [48, 50, '48'], [36, 50, '36'], [24, 50, '24'], [16, 50, '16'],
]) {
  const figure = document.createElement('figure');
  const span = document.createElement('span');
  Object.assign(span.style, { width: `${size}px`, height: `${size}px`, borderRadius: `${corner}%` });
  span.append(Object.assign(new Image(), { alt: '' }));
  figure.append(span, label);
  $('sizes').append(figure);
}

PAIRS.forEach(({ hair, face }, i) => {
  const label = document.createElement('label');
  const radio = document.createElement('input');
  radio.type = 'radio';
  radio.name = 'colours';
  radio.ariaLabel = `${word(hair)} and ${word(face)}`;
  label.title = radio.ariaLabel;
  radio.onchange = () => {
    show(withPair(number, i), { sameFace: true });
    announce();
  };
  label.append(radio, document.createElement('span'));
  $('colours').append(label);
});

const name = $('name');
name.oninput = () => {
  show(peekNumber(name.value));
  announce();
};

function fillWall() {
  $('wall').replaceChildren(
    ...Array.from({ length: 120 }, () => {
      const n = Math.floor(Math.random() * PEEK_COUNT);
      const button = document.createElement('button');
      button.type = 'button';
      button.ariaLabel = `Peek ${say(n)}`;
      button.innerHTML = peekSvg(n);
      button.onclick = () => {
        name.value = '';
        name.placeholder = 'Type a name';
        show(n, { enter: true });
        announce();
        const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
        scrollTo({ top: 0, behavior: calm ? 'auto' : 'smooth' });
      };
      return button;
    }),
  );
}
$('shuffle').onclick = fillWall;

$('save').onclick = () => {
  const size = 960;
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = size;
  canvas.getContext('2d').putImageData(new ImageData(peekPixels(number, size), size), 0, 0);
  const file = `peek-${number}.png`;
  canvas.toBlob((blob) => {
    const link = document.createElement('a');
    link.href = URL.createObjectURL(blob);
    link.download = file;
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 10_000);
  }, 'image/png');
};

show(peekNumber(name.value), { enter: true });
fillWall();
