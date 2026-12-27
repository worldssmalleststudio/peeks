// What a Peek looks like. Everything else is made from this, see settle.mjs.

/** The starting number. It goes in front of every text before hashing. */
export const SALT = 'v700160:';

// ---------- colours ----------

export const [WHITE, BLACK, GOLD] = ['ffffff', '1b1726', 'ffc83d'];
const FACE = {
  cream: 'fff3e4', peach: 'ffdac6', tan: 'ffc9a3', butter: 'ffe9a8', mint: 'c4f0d6', jade: 'a8e6c4',
  aqua: 'bdefea', sky: 'c3ddff', lilac: 'ded3ff', rose: 'ffd3e0', lime: 'e6f4b4',
};
/** Hair, and the faces that go with it. */
export const LIGHT_PAIRS = [
  'ff8468 cream butter',
  'e5492f cream peach butter rose',
  'c9522f cream peach butter tan mint',
  '7e4828 cream peach butter tan rose',
  '5e3524 peach tan butter mint sky',
  'd98a00 cream butter',
  '55751c cream lime butter peach',
  '1f5b49 jade cream butter peach lime',
  '1f7d5c mint cream lime butter rose',
  '0f7c78 aqua cream butter peach mint',
  '2f62d6 sky cream butter peach lilac',
  '3f6fe8 cream sky butter rose',
  '212c4f sky peach butter rose lilac',
  '2c4a7c sky tan cream mint',
  '6c44cc lilac cream butter rose mint',
  '4c2f70 lilac rose tan peach aqua',
  'db3f6e rose cream butter peach sky',
  '2b2f3a mint lilac cream aqua tan',
  'f0588e cream rose butter',
  '8c2f4b rose cream peach butter',
  'a63d9b rose lilac cream butter',
  '3b3fa8 lilac sky rose butter',
  '1b8fa8 aqua cream butter rose',
  '3e8e41 lime cream butter peach',
  '5a6472 sky cream mint rose',
  'b8336a peach cream lilac aqua',
  '14505c jade tan butter aqua',
].flatMap((line) => {
  const [hair, ...faces] = line.split(' ');
  return faces.map((name) => [hair, FACE[name]]);
});
/** A dark face with light hair. Never given by name, only chosen. */
export const DARK_PAIRS = [
  'c3ddff 2f62d6', 'ffd3e0 db3f6e', 'c4f0d6 1f7d5c', 'ded3ff 6c44cc', 'ffdac6 c9522f', 'ffe9a8 7e4828',
  'bdefea 0f7c78', 'ffd25e 212c4f', 'ffa6c9 4c2f70', 'ff8468 212c4f', 'ffcb47 2b2f3a', 'cdbbff 2b2f3a',
].map((line) => line.split(' '));

const channels = (c) => [0, 2, 4].map((i) => parseInt(c.slice(i, i + 2), 16));
/** `t` percent of the way from one colour to another. */
export const mix = (a, b, t) => {
  const to = channels(b);
  return channels(a).map((v, i) => Math.floor((v * (100 - t) + to[i] * t) / 100).toString(16).padStart(2, '0')).join('');
};
const apart = (a, b) => channels(a).reduce((sum, v, i) => sum + Math.abs(v - channels(b)[i]), 0);
const brightness = (c) => {
  const [r, g, b] = channels(c).map((v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};

export const light = ([hair, face]) => {
  const warm = [FACE.rose, FACE.tan, FACE.peach].includes(face);
  return [hair, face, mix(hair, '140e22', 78), warm ? 'ff6b8e' : 'ff86a0', 'ff5f86'];
};
export const dark = ([hair, face]) => [hair, face, hair, mix(face, WHITE, 24), mix(face, WHITE, 24)];
/** Hair, face, ink, cheek and tongue of every pair. A dark face has ink in the colour of its hair. */
export const COLOURS = [...LIGHT_PAIRS.map(light), ...DARK_PAIRS.map(dark)];

// ---------- hair ----------

// The row where the face starts, for each column. A Peek has one of these at one of three heights.
const PLAIN_HEADS = [
  '665555555566', '666554455666', '666655544445', '544445556666', '655444444556', '666543345666', '665544556655',
  '566556655665', '444456654444', '345555555543', '444455556666', '666655554444', '444444666666', '666666444444',
  '555543345555',
];
const HAIRCUTS = [
  ...PLAIN_HEADS,
  '444555566677', '777666555444', '656565656565', '766655556667', '555667766555', '776655555555', '555555556677',
  '544566665445', '665566556655', '655566665556', '433344555666', '666555443334', '554444444455', '765544445567',
  '666777777666', '665544445566', '544455554445', '665555665555', '444566665444', '655544445556', '566655556665',
  '455566665554', '664444446666', '555444555666', '665566665566', '776544445677', '544566654455', '666544566654',
  '456665566654', '667755557766', '556677665544',
];
/** From set 3 on. Each also comes mirrored, and at the same three heights. */
const MORE_HAIRCUTS = [
  '334455667777', // side sweep
  '333555557777', // steps
  '444444446777', // side lock
  '456745674567', // saw
  '465746475656', // messy
  '573657365736', // zigzag
  '664466446644', // wide teeth
  '447744447744', // two locks
  '566775566775', // waves
  '456654456654', // scallops
  '888885588888', // a gap in the fringe. Only a row higher than this fits, and two or three rows higher is the tall tuft below
  '663366666666', // a gap at the side
  '444774444444', // a lock at the side
  '333333456764', // curl
  '666636663666', // broken fringe
  '777765433333', // big swoosh
];
/** With ears or a tuft. They show which way is up. */
const EARED_HEADS = [
  '533555555335', '533355555555', '555555553335',
  // round head, round ears, cat ears, bunny, one bent ear, curls, crown, tall tuft, twin buns, big round, side bun
  '654333333456', '543345543345', '534555555435', '551155551155', '551155553355', '544554455445', '553553355355',
  '555552255555', '533355553335', '755433334557', '433345555555',
];
/** From this eared head on, the eyes stay below the ears. */
const FIRST_HIGH_HEAD = 3;
/** Under a hat, never flat. */
const CUTS = ['766555555667', '666665555555', '555555566666', '555566665555', '566556655665', '665566665566'];
/** Stepping in from the left. The last two columns stay empty. */
const PLAIN_STEPS = ['4332222334', '4333333334', '4322223345'];
const EARED_STEPS = ['3113331134', '2133333124', '3223223223', '3300330033', '4333123334', '3113333334', '3212222123'];

const moved = (shape, by) => shape.replace(/./g, (row) => Number(row) + by);
const mirrored = (shape) => [...shape].reverse().join('');
/** Not lower than leaves room for a mouth, and each only once. */
const atHeights = (shapes) => [
  ...new Set(
    shapes.flatMap((shape) =>
      [-1, 0, 1].filter((by) => Math.max(...shape.slice(1, 11)) + by < 8).map((by) => moved(shape, by)),
    ),
  ),
];
const haircuts = atHeights(HAIRCUTS);
const moreHaircuts = atHeights(MORE_HAIRCUTS.flatMap((shape) => [shape, mirrored(shape)]));
const everyHaircut = [...haircuts, ...moreHaircuts];
const deepest = (shape) => Math.max(...shape.slice(1, 11));
export const SHAPES = {
  haircuts,
  moreHaircuts,
  moreHaircutLines: MORE_HAIRCUTS,
  /** Short enough for any eyes above a muffler. */
  mufflerHaircuts: everyHaircut.filter((shape) => deepest(shape) < 6 && Math.max(shape[0], shape[11]) < 7),
  heads: [PLAIN_HEADS, EARED_HEADS],
  steps: [PLAIN_STEPS, EARED_STEPS],
  cuts: CUTS,
  firstHighHead: FIRST_HIGH_HEAD,
};

// ---------- dyed hair ----------

/** A second colour in the hair. */
export const DYES = [WHITE, GOLD, 'ff7eb0', '7fd3ff', '7be0a8', 'b79bff', 'e5383b', '2f62d6', '6c44cc'];
/**
 * The dyes for each pair, as positions in DYES. They stand out from both hair and face. White vanishes into a white page, so
 * hair that is dyed up to the edge of the picture leaves it out. Those pairs have five, so that there are always four.
 */
export const DYE_OF = `
  3478 03578 3578 03578 03578 04578 3578 03578 03578 03578 01578 2578 02578 02357 03578 02457 02567 05678 02357 02567
  01267 3578 03578 2578 2578 02578 02578 02568 2568 02356 02568 2356 02568 2568 2568 02356 04568 01256 2356 02356
  02356 02568 01256 2346 02356 02356 01246 2346 01246 02346 01246 01267 02567 02356 04567 01267 01256 02356 2356 01256
  01246 2346 02356 02456 01256 01246 02456 02356 02356 01256 04578 3478 03578 03578 01578 02567 01678 2567 02567 05678
  3478 01478 03478 02457 2357 02357 02357 01245 01245 1345 02345 01246 01256 02456 02356 01256 1246 02356 01246 2568
  2568 02568 02568 01256 2345 01256 02456 03457 3457 01247 01257 02568 02356 02356 01256 1256 4578 2678 1246 2578
  5678 2678 5678 04678 03478 5678 1678
`.trim().split(/\s+/);
/** How it is dyed, and how many patterns there are for each haircut. SPEC.md says what they look like. */
export const DYED = [
  { name: 'dyed stripe', patterns: 45, weight: 6 },
  { name: 'dyed patch', patterns: 10, weight: 2 },
  { name: 'dyed half', patterns: 2, weight: 2 },
  { name: 'dyed tips', patterns: 1, weight: 1 },
];

// ---------- tape in the hair ----------

const contrast = (a, b) => {
  const [lighter, darker] = [brightness(a), brightness(b)].sort((x, y) => y - x);
  return (lighter + 0.05) / (darker + 0.05);
};
const TAPE_COLOURS = [
  'ff6fa8', 'ffc93c', '35b7f1', '4fd08a', 'f0453a', // bright
  'ffc2dc', 'bdebff', 'c9f7dc', // for hair in between
  '5b2bb0', '1c3f9e', '0f5a3c', '8a1230', // for light hair
];
/** The four colours that tape can have in this hair: the first ones that stand out from it. */
export const tapeColours = ([hair]) => TAPE_COLOURS.filter((colour) => contrast(colour, hair) >= 2.2).slice(0, 4);
/**
 * Each has a picture, on the left side of the head, and also comes mirrored. Its letters are up to four of the tape colours.
 * It goes on every haircut that has hair below all of the tape too, and room for a mouth.
 */
export const TAPES = [
  { name: 'two strips of tape', weight: 3, picture: ['', '.AAAA', '', '.BBBB'] },
  { name: 'tape in three colours', weight: 4, picture: ['', '.AAA', '.BBB', '.CCC'] },
  { name: 'taped lock', weight: 2, picture: ['', '', 'AAA', '', 'BBB'] },
  { name: 'little bits of tape', weight: 1, picture: ['', '.AA....CC', '', '....BB...DD'] },
].map((tape) => ({
  ...tape,
  haircuts: everyHaircut.filter(
    (shape) =>
      deepest(shape) < 7 && Math.max(shape[0], shape[11]) < 8 &&
      tape.picture.every((row, y) => [...row].every((letter, x) => letter === '.' || shape[x] > y + 1)),
  ),
}));

// ---------- faces ----------

// Eyes: 0 flat, 1 tall, 2 dots, 3 big, 4 and 5 a wink, 6 smiling, 7 Boom, 8 UwU. The gap moves them in.
// Mouth: 0 none, 1 small, 2 smile, 3 tongue out, 4 open, 5 cat, 6 cat with its tongue out.
const looks = [];
for (let eyes = 0; eyes < 6; eyes++)
  for (let gap = 0; gap < 3; gap++)
    for (let cheeks = 0; cheeks < 2; cheeks++)
      for (let mouth = 0; mouth < 5; mouth++) {
        if (eyes === 3 && gap === 2) continue; // big eyes need room
        if (eyes > 3 && (gap === 0 || mouth === 0)) continue; // a wink needs a mouth
        if (mouth === 2 && (gap > 0 || eyes > 3)) continue; // a wide smile must not touch the eyes
        if (!cheeks && !mouth) continue; // never a blank face
        looks.push([eyes, gap, cheeks, mouth]);
      }
const smiling = [0, 1].flatMap((cheeks) => [1, 3, 4].map((mouth) => [6, 0, cheeks, mouth]));
const cats = (eyes, gap) => [0, 1].flatMap((cheeks) => [5, 6].map((mouth) => [eyes, gap, cheeks, mouth]));
/** The looks for each choice of eyes. */
export const LOOKS = [
  [
    ...looks.filter(([eyes]) => eyes < 4),
    ...smiling,
    ...[0, 1, 2, 3].flatMap((eyes) => [...cats(eyes, 0), ...cats(eyes, 1)]),
    ...cats(6, 0),
  ],
  looks.filter(([eyes]) => eyes > 3),
  [[7, 2, 0, 0]],
  cats(8, 0),
];

// ---------- things to wear ----------

const AMBER = 'e09a12';
export const ACCENTS = ['e5492f', '2f62d6', '2fb887', 'f0588e', '8b6bf0', 'ff9a2e'];
/** The accents, from the one that stands out most from this hair and face. */
export const accents = ([hair, face]) => {
  const score = (c) => Math.min(apart(hair, c), apart(face, c));
  return [...ACCENTS].sort((a, b) => score(b) - score(a));
};
/** Lighter hair around a hat that has nearly the same colour. */
const around = (near, [hair]) => (near ? { '.': mix(hair, WHITE, 45) } : {});
/** Most hats: one set of colours for everybody. */
const hat = (variants) => (pair, variant) => {
  const colours = variants[variant];
  return { ...colours, ...around(apart(pair[0], Object.values(colours)[0]) < 110, pair) };
};
export const isDark = ([hair, , ink]) => ink === hair;
/** On a dark face, what sits on it is lighter. */
const onFace = (pair, colour) => (isDark(pair) ? mix(colour, WHITE, 72) : colour);
/** Glasses: some colours for each variant, and a glint on the lenses. */
const frames = (variants) => (pair, variant) => ({
  ...Object.fromEntries(Object.entries(variants[variant]).map(([letter, colour]) => [letter, onFace(pair, colour)])),
  W: isDark(pair) ? BLACK : WHITE,
});
const NO_HAT = Array(6).fill('............');
const accented = (colours) => (pair, variant) => colours(accents(pair)[variant]);
const PETALS = ['ff7eb0', WHITE, '8b6bf0'];
const PANS = [
  { S: 'a9b4c6', L: 'e6ecf5', D: '6f7b91', H: '4a5368' },
  { S: 'e5383b', L: 'ff9c94', D: 'a81f2b', H: BLACK },
  { S: '2f7bff', L: 'a9ccff', D: '1c4fb0', H: BLACK },
];
const LACE_UPS = [['e5383b', 'a81f2b'], ['2f7bff', '1c4fb0'], [BLACK, '0e0b15']].map(([R, D]) => ({ R, D, W: WHITE }));
const CLAY = { T: 'd9703f', L: 'f4a070', D: 'a84e28', G: '6cc24a', E: '3f8f34' };

/**
 * Each has a picture that starts at the top row, how many variants there are, and the colours of the letters in it. A dot
 * shows what is below. `wear` is a position in WEAR. `set` is the release it came with, if that is not the first. The ones
 * with an `over` go on any head and hide the eyes. It is 1 for glasses
 * with a crooked smile below, 2 for other glasses, and 3 for an eye patch.
 */
export const ACCESSORIES = [
  {
    name: 'shades', wear: 2, over: 1, variants: 1, colours: () => ({ K: BLACK, W: WHITE, S: '8da2c8' }),
    picture: [...Array(6).fill('............'), 'KKKKKKKKKKKK', '.KWKK..KWKK.', '.KKSK..KKSK.'],
    /** The only glasses that fit when stepping in. */
    stepping: [...Array(5).fill('............'), 'KKKKKKKKKK..', '.KWK..KWK...', '.KKS..KKS...'],
  },
  {
    name: 'glasses3d', wear: 2, over: 1, variants: 1, colours: () => ({ W: WHITE, R: 'ff3b3b', B: '2fa8ff' }),
    picture: [...Array(6).fill('............'), 'WWWWWWWWWWWW', 'WRRRWWWWBBBW', 'WRRRW..WBBBW', 'WWWWW..WWWWW'],
  },
  {
    // It covers all but the eyes, and only winks.
    name: 'ninja', wear: 2, variants: 3,
    colours: (pair, variant) => ({ M: mix(pair[0], BLACK, 72), A: accents(pair)[variant] }),
    picture: [
      '............', 'MMMMMMMMMMMM', 'MMMMMMMMMMMM', 'AAAAAAAAAAAA', 'AAAAAAAAAAAA', 'MMMMMMMMMMMM',
      'M..........M', 'M..........M', 'M..........M', 'MMMMMMMMMMMM', 'MMMMMMMMMMMM', 'MMMMMMMMMMMM',
    ],
  },
  {
    name: 'bow', wear: 1, variants: 3, colours: accented((c) => ({ A: c, D: mix(c, BLACK, 35) })),
    picture: ['............', '......AA.AA.', '......AADAA.', '......AD.DA.'],
  },
  {
    name: 'flower', wear: 1, variants: 3, colours: accented((c) => ({ A: c, C: c === 'ff9a2e' ? WHITE : GOLD })),
    picture: ['............', '..A.........', '.ACA........', '..A.........'],
  },
  {
    name: 'sprout', wear: 1, variants: 3,
    colours: ([hair], variant) => {
      const all = [['7bd88f', '3e9e5c'], [GOLD, AMBER], ['ff9ec0', 'd65a8a'], [WHITE, 'c9d2e3']];
      const nearest = all.reduce((a, b) => (apart(hair, b[0]) < apart(hair, a[0]) ? b : a));
      const [L, D] = all.filter((c) => c !== nearest)[variant];
      return { L, D };
    },
    picture: ['............', '...L...LL...', '...LL.LL....', '.....D......', '.....D......'],
  },
  {
    name: 'beanie', wear: 1, variants: 3, colours: accented((c) => ({ A: c, D: mix(c, BLACK, 28), W: WHITE })),
    picture: ['.....WW.....', '...AAAAAA...', '..AAAAAAAA..', '.AAAAAAAAAA.', '.DDDDDDDDDD.'],
  },
  {
    name: 'headband', wear: 1, variants: 3, colours: accented((c) => ({ A: c, L: mix(c, WHITE, 45) })),
    picture: ['............', '............', 'LLLLLLLLLLLL', 'AAAAAAAAAAAA'],
  },
  {
    name: 'party', wear: 1, variants: 3,
    colours: hat(['ff7eb0', '3f8cff', '2fb887'].map((A) => ({ Y: GOLD, A, W: WHITE }))),
    picture: ['.....YY.....', '.....AA.....', '....AWWA....', '....AAAA....', '...WWAAWW...'],
  },
  {
    name: 'chick', wear: 1, variants: 1, colours: hat([{ Y: GOLD, K: BLACK, O: 'ff9a2e', D: AMBER }]),
    picture: ['.....YYY....', '.....YKYO...', '..Y.YYYYY...', '..YYDDYYY...', '...YYYYY....'],
  },
  {
    name: 'star', wear: 1, variants: 3, colours: hat([GOLD, 'ff9ec0', '7fd3ff'].map((Y) => ({ Y }))),
    picture: ['........Y...', '.......YYY..', '......YYYYY.', '.......YYY..', '.......Y.Y..'],
  },
  {
    name: 'crown', wear: 2, variants: 3, colours: accented((A) => ({ Y: GOLD, D: AMBER, A })),
    picture: ['............', '..Y..YY..Y..', '..Y..YY..Y..', '..YYYAAYYY..', '..DDDDDDDD..'],
  },
  {
    name: 'wizard', wear: 2, variants: 3,
    colours: (pair, variant) => {
      const H = ['5b3fd6', '27315f', '8e2f5c'][variant];
      return { H, Y: GOLD, W: WHITE, ...around(Math.abs(brightness(pair[0]) - brightness(H)) < 0.05, pair) };
    },
    picture: ['......HHH...', '....HHYHH...', '...HHHHHH...', '..YYYWWYYY..', 'HHHHHHHHHHHH'],
  },
  {
    name: 'halo', wear: 2, variants: 1, colours: () => ({ Y: GOLD }),
    picture: ['....YYYY....', '..YY....YY..', '....YYYY....'],
  },
  {
    name: 'flames', wear: 2, variants: 2,
    colours: (_, variant) =>
      [{ R: 'f2542d', O: 'ff9a2e', Y: 'ffd84d' }, { R: '2f7bff', O: '7fd3ff', Y: WHITE }][variant],
    picture: ['.....R......', '...R.OR.R...', '.R.OROO.OR..', '.OROOOOROOR.', 'RYYYYYYYYYYR'],
  },
  {
    name: 'frog', wear: 2, variants: 1, colours: hat([{ G: '6cc24a', W: WHITE, K: BLACK, D: '3f8f34' }]),
    picture: ['.GGG....GGG.', '.GWK....KWG.', 'GGGGGGGGGGGG', 'GGGGGGGGGGGG', 'GDDDDDDDDDDG'],
  },
  {
    name: 'flowers', wear: 2, variants: 3,
    colours: hat([0, 1, 2].map((i) => ({ G: '6cc24a', Y: GOLD, P: PETALS[i], W: PETALS[(i + 1) % 3], B: PETALS[(i + 2) % 3] }))),
    picture: ['............', '............', '.P...W...B..', 'PYPGWYWGBYBG', 'GPGGGWGGGBGG'],
  },
  {
    name: 'propeller', wear: 2, variants: 1, colours: hat([{ R: 'e5383b', Y: GOLD, K: '8d97ab', A: '3f8cff' }]),
    picture: ['..RRRKKYYY..', '.....KK.....', '...AAYYRR...', '..AAAYYRRR..', '.AAAAYYRRRR.'],
  },
  {
    name: 'cowboy', wear: 2, variants: 2, colours: hat([{ B: '9a5b2e', D: '6e3d1c' }, { B: '3a3340', D: 'c9d2e3' }]),
    picture: ['...BB..BB...', '...BBBBBB...', '...BBBBBB...', 'B..DDDDDD..B', 'BBBBBBBBBBBB'],
  },
  {
    name: 'tophat', wear: 2, variants: 3,
    colours: hat(['e5383b', '3f8cff', GOLD].map((A) => ({ K: BLACK, A }))),
    picture: ['...KKKKKK...', '...KKKKKK...', '...KKKKKK...', '...AAAAAA...', '.KKKKKKKKKK.'],
  },
  {
    name: 'cooking pot', wear: 2, variants: 3, colours: hat(PANS),
    picture: ['............', '....SSSS....', '..HHLSSSHH..', '....LSSS....', '...DDDDDD...'],
  },
  {
    name: 'saucepan', wear: 2, variants: 3, colours: hat(PANS),
    picture: ['............', '............', '...LSSS.....', '...LSSSHHHH.', '..DDDDDD....'],
  },
  {
    name: 'flower pot', wear: 2, variants: 1, colours: hat([CLAY]),
    picture: ['............', '....TTTT....', '....LTTT....', '....LTTT....', '...DDDDDD...'],
  },
  {
    name: 'potted plant', wear: 2, variants: 1, colours: hat([CLAY]),
    picture: ['....GG.GG...', '.....GE.....', '...DDDDDD...', '....LTTT....', '....LTTT....'],
  },
  {
    name: 'sock', set: 2, wear: 1, variants: 3,
    colours: hat([['ff7eb0', 'ff7eb0'], ['2fb887', 'ffd84d'], ['8b6bf0', 'ff9a2e']].map(([T, A]) => ({ S: WHITE, T, A }))),
    picture: ['....SSSSTT..', '....TSSSTT..', '....SSS.....', '....AAA.....', '....SSS.....'],
  },
  {
    name: 'fried egg', set: 2, wear: 1, variants: 1, colours: hat([{ W: WHITE, Y: 'ffc21f', L: 'ffe08a' }]),
    picture: ['............', '............', '...WWWWW....', '..WWLYYWWWW.', '.WWWYYYWWW..'],
  },
  {
    name: 'shoe', set: 2, wear: 2, variants: 3, colours: hat(LACE_UPS),
    picture: ['............', '..DDD.......', '..RRRWR.....', '..RRRRWRRR..', '..WWWWWWWWW.'],
  },
  {
    name: 'upside-down shoe', set: 2, wear: 2, variants: 3, colours: hat(LACE_UPS),
    picture: ['............', '...WWWWWWWW.', '...RRRRWRRR.', '...RRRRW....', '...DDDD.....'],
  },
  {
    name: 'traffic cone', set: 2, wear: 2, variants: 1, colours: hat([{ O: 'ff7a1a', W: WHITE, D: 'd95b05' }]),
    picture: ['.....OO.....', '.....OO.....', '....WWWW....', '....OOOO....', '..DDDDDDDD..'],
  },
  {
    name: 'cat', set: 2, wear: 2, variants: 3,
    colours: hat([
      { C: 'ff9a3d', K: BLACK, D: 'd9731a' }, { C: '4a4458', K: 'ffd84d', D: '332e40' }, { C: 'f4f1ea', K: BLACK, D: 'd8d2c4' },
    ]),
    picture: ['............', '.D.....C..C.', 'D......CCCC.', 'D.CCCDCCKCK.', '.CCCDCCCCCC.'],
  },
  {
    name: 'classic shades', set: 2, wear: 2, over: 2, variants: 6,
    colours: frames([BLACK, '6b3f22', '1c2f6b', 'b3202c', '1f5b49', '4c2f70'].map((K) => ({ K }))),
    picture: [...NO_HAT, 'KKKKKKKKKKKK', 'KWKKK..KWKKK', '.KKKK..KKKK.', '..KK....KK..'],
  },
  {
    name: 'aviators', set: 2, wear: 2, over: 2, variants: 6,
    colours: frames(['6b3f22', '27315f', '1f5b49', '4c2f70', '2b2f3a', 'a63a1e'].map((G) => ({ G, D: mix(G, '140e22', 45) }))),
    picture: [...NO_HAT, '.GGGGDDGGGG.', 'GWGGG..GWGGG', 'GGGGG..GGGGG', '.GGG....GGG.'],
  },
  {
    name: 'round glasses', set: 2, wear: 2, over: 2, variants: 6,
    colours: frames(['2f62d6', '1f7d5c', '6c44cc', BLACK, '0f7c78', 'a81f2b'].map((G) => ({ G, K: BLACK }))),
    picture: [...NO_HAT, '.GGG....GGG.', 'GWGGGKKGWGGG', 'GGGGG..GGGGG', '.GGG....GGG.'],
  },
  {
    name: 'ski goggles', set: 2, wear: 2, over: 2, variants: 6,
    colours: (pair, variant) => {
      const [A, B, C] = [['ff7eb0', 'ff9a2e', 'ffd84d'], ['2fa8ff', '8b6bf0', 'ff7eb0'], ['ffd84d', 'ff7a1a', 'e5383b']][variant % 3];
      return { S: onFace(pair, variant < 3 ? BLACK : '27315f'), A, B, C, W: WHITE };
    },
    picture: [...NO_HAT, 'SSSSSSSSSSSS', 'SAABBBBCCCCS', 'SAWBBBBCCCCS', '.SSSS..SSSS.'],
  },
  {
    // The other eye is flat or tall.
    name: 'patch', set: 2, wear: 2, over: 3, variants: 2,
    colours: (pair, variant) => {
      const [, face, ink] = pair;
      return { K: onFace(pair, BLACK), I: ink, F: variant ? face : ink, T: variant ? ink : face };
    },
    picture: [
      ...NO_HAT.slice(3), 'KK..........', '..KK........', '....KK.....K', '..T...KKKKK.', '..IF..KKKKK.', '.......KKK..',
    ],
  },
];

// ---------- tears, stickers and mufflers ----------

const [WATER, DEEP_WATER, GLINT] = ['2f9bff', '1b6fe0', 'a9dcff'];
/** Blue with a lighter glint, or on a dark face light blue with a white one. */
const tears = (pair) => (isDark(pair) ? { A: GLINT, B: WHITE } : { A: WATER, B: GLINT });
/** This one is on the hair, so it has the first blue that stands out from that. */
const sweat = ([hair]) => {
  const A = [WATER, GLINT, DEEP_WATER].find((c) => contrast(c, hair) >= 1.89);
  return { A, B: A === GLINT ? WHITE : GLINT };
};
const sticker = (variants) => (pair, variant) => {
  const [A, B] = variants[variant];
  return { A: onFace(pair, A), B };
};
/** All looks with these eyes and mouths. */
const wearing = (eyes, mouths, cheeks = [0]) =>
  LOOKS[0].filter(([e, , c, m]) => eyes.includes(e) && mouths.includes(m) && cheeks.includes(c));
/** Eyes of one column that are close together are next to the mouth, and so is what comes down from them. */
const besideMouth = ([eyes, gap, , mouth]) => (eyes === 1 || eyes === 2) && gap === 2 && mouth > 0;

/** Red, blue, green, violet and pink: as it is, then darker, much darker, and lighter. And the stripes at the end. */
const WOOL = [
  ['e23b3b', 'a82432', '6b0f1e', 'ff8a7a'], ['2c6be0', '1c489e', '13265e', '5aa9ff'], ['1f8a5b', '14603f', '0a3a26', '4fd08a'],
  ['7a45d6', '54289e', '33135f', 'a27bf0'], ['ee5a8a', 'b73462', '701a3c', 'ff8fbd'],
];
const STRIPES = ['ffe9d6', 'ffd23f', 'f5f0dc', 'ffb3d0', 'fff0f4'];
/** The first of those that stands out from this hair, and from every face that goes with it. The folds are a step darker. */
const muffler = (pair, variant) => {
  const faces = COLOURS.filter((other) => other[0] === pair[0] && isDark(other) === isDark(pair)).map(([, face]) => face);
  const wool = WOOL[variant];
  const at = wool.findIndex((c) => contrast(c, pair[0]) >= 1.35 && faces.every((face) => contrast(c, face) >= 2.1));
  if (at < 0) throw new Error(`No wool number ${variant} for the hair ${pair[0]}`);
  return { A: wool[at], B: wool[[1, 2, 1, 0][at]], C: STRIPES[variant] };
};
/** Up to the nose there is no mouth to see, so these are only eyes. With a hat, there is one row for them. */
const EYES_OF_ONE_ROW = [0, 2].flatMap((eyes) => [0, 1, 2].map((gap) => [eyes, gap, 0, 0]));
const EYES_OF_TWO_ROWS = [[1, 0], [1, 1], [1, 2], [3, 0], [3, 1], [4, 1], [4, 2], [5, 1], [5, 2], [6, 0]].map(([eyes, gap]) => [eyes, gap, 0, 0]);
const UP_TO_THE_NOSE = {
  name: 'muffler up to the nose', eyes: 7, column: 0, follows: 0, row: 1, highest: 8, lowest: 9, sides: '1', variants: 5, colours: muffler,
  picture: ['AAAAAAAAAAAA', 'AAAAAAAAAAAA', 'BBBBBBBBBBBB', 'AAAAAAAAAAAA'],
};
const WITH_AN_END = {
  ...UP_TO_THE_NOSE, name: 'muffler with a hanging end', eyes: 8, sides: '12',
  picture: ['AAAAAAAAAAAA', 'BBBBBBBAAABB', 'AAAAAABAAABA', 'AAAAAABCCCBA'],
};
const KNITTED = {
  ...UP_TO_THE_NOSE, name: 'knitted muffler', eyes: 6, row: 2, highest: 9, lowest: 10, picture: ['AAABAAABAAAB', 'AABAAABAAABA', 'ABAAABAAABAA'],
};

/**
 * What can be on a face, for the eyes part `eyes`. The picture is the one on the left. It starts at `column`, further in
 * with the gap of the eyes if it `follows` them, and with 2 also one more for eyes of one column. It starts `row` rows
 * below the eyes, but not below the row `lowest`, and not above the row `highest`. `sides` are the choices there are: 0 both, 1 left, 2 right. The ones with
 * `hair` need a head with only hair: a drop on it, or more room for eyes and mouth above a muffler. They come last among those
 * with the same eyes. No look here has cheeks or a mouth where the picture goes, and the tests check that.
 */
export const MARKS = [
  {
    name: 'crying a river', eyes: 4, column: 1, follows: 1, row: 0, lowest: 9, sides: '012', variants: 1, colours: tears,
    picture: ['AA', 'BA', 'AA', 'AB', 'AA', 'BA', 'AA', 'AB'], looks: wearing([0, 1, 2, 3], [0, 1, 2, 3, 4]),
  },
  {
    name: 'laughing tears', eyes: 4, column: 0, follows: 0, row: -1, lowest: 8, sides: '012', variants: 1, colours: tears,
    picture: ['A', 'BA', 'AA'], looks: wearing([0, 3, 6], [1, 2, 3, 4, 5, 6]),
  },
  {
    name: 'trickle', eyes: 4, column: 1, follows: 2, row: 0, lowest: 9, sides: '12', variants: 1, colours: tears,
    picture: ['A', 'B', 'A', 'A', 'B', 'A', 'A', 'B'], looks: wearing([0, 1, 2, 3], [0, 1, 2, 3, 4]).filter((look) => !besideMouth(look)),
  },
  {
    name: 'big tear', eyes: 4, column: 0, follows: 2, row: 0, lowest: 8, sides: '12', variants: 1, colours: tears,
    picture: ['.A', 'AA', 'BA'], looks: wearing([0, 2], [0, 1, 2, 3, 4]).filter((look) => !besideMouth(look)),
  },
  {
    name: 'sweat drop', eyes: 4, hair: true, column: 1, follows: 0, row: 0, lowest: 0, sides: '2', variants: 1, colours: sweat,
    picture: ['.A', 'AAA', 'AAB'], looks: wearing([0, 1, 2, 3], [0, 1, 2, 3, 4], [0, 1]),
  },
  {
    name: 'flower sticker', eyes: 5, column: 1, follows: 0, row: 1, lowest: 9, sides: '12', variants: 3,
    colours: sticker([['f0408a', 'ffd84d'], ['7a4de0', 'ffd84d'], ['2f7bff', WHITE]]),
    picture: ['.A', 'ABA', '.A'], looks: wearing([0, 1, 2, 3, 6], [1, 2, 3, 4]),
  },
  {
    name: 'heart sticker', eyes: 5, column: 1, follows: 0, row: 1, lowest: 9, sides: '12', variants: 3,
    colours: sticker([['e5383b'], ['f0408a'], ['7a4de0']]),
    picture: ['A.A', 'AAA', '.A'], looks: wearing([0, 1, 2, 3, 6], [1, 2, 3, 4]),
  },
  {
    name: 'face paint', eyes: 5, column: 1, follows: 1, row: 1, lowest: 10, sides: '0', variants: 3,
    colours: sticker([['d81b1b'], ['1f5fe0'], ['14803c']]),
    // Below flat eyes it would be a second pair of them, and with eyes closer together a part of the mouth.
    picture: ['AA'], looks: wearing([1, 2, 3], [1, 2, 3, 4]).filter(([, gap]) => !gap),
  },
  // There is a row of face between a muffler and the eyes or the mouth, or dark ink would run into dark wool.
  { ...KNITTED, looks: wearing([0, 2], [0, 1], [0, 1]) },
  {
    ...KNITTED, hair: true,
    looks: [...wearing([1, 3, 6], [0, 1], [0, 1]), ...LOOKS[1].filter(([, , , mouth]) => mouth === 1)],
  },
  { ...KNITTED, hair: true, row: 3, looks: wearing([0, 2], [2, 3, 4], [0, 1]) },
  { ...UP_TO_THE_NOSE, looks: EYES_OF_ONE_ROW },
  { ...UP_TO_THE_NOSE, hair: true, looks: EYES_OF_TWO_ROWS },
  { ...WITH_AN_END, looks: EYES_OF_ONE_ROW },
  { ...WITH_AN_END, hair: true, looks: EYES_OF_TWO_ROWS },
];

// ---------- sets and blocks ----------

// People keep their face when new designs come out. So once a set is released, nothing of it may change: not its chances,
// not its blocks, and none of the shapes, looks, colours and pictures above that they use. New ones go on the end.

/** Each release of designs is a set, with its own chances out of 1,000 and its own stars. */
export const SETS = [
  {
    POSES: [
      { name: 'Front', chance: 907, stars: 0 },
      { name: 'Turned', chance: 45, stars: 1 },
      { name: 'Hanging', chance: 45, stars: 1 },
      { name: 'Stepping in', chance: 3, stars: 5 },
    ],
    WEAR: [
      { name: 'Nothing', chance: 845, stars: 0 },
      { name: 'Something small', chance: 120, stars: 1 },
      { name: 'Something special', chance: 35, stars: 3 },
    ],
    HEADS: [
      { name: 'Plain hair', chance: 840, stars: 0 },
      { name: 'Ears or a tuft', chance: 160, stars: 1 },
    ],
    EYES: [
      { name: 'Both open', chance: 879, stars: 0 },
      { name: 'Wink or twitch', chance: 100, stars: 1 },
      { name: 'Boom', chance: 1, stars: 5 },
      { name: 'UwU', chance: 20, stars: 2 },
    ],
  },
];
/** The set for whoever does not ask for one. Only a new major version may change it, or a new 0.x version before 1.0. */
export const DEFAULT_SET = 2;
/** What the parts become when they do not go together. */
export function fitting(pose, wear, head, eyes) {
  if (head > 1 && (pose || wear || eyes === 2)) head = 0; // dyed hair and tape are for a Peek that wears nothing and just looks in
  if (wear === 1) head = 0; // small things need flat hair
  if (wear === 0 && (pose === 1 || pose === 2)) head = 1; // something has to show which way is up
  if (eyes === 2 && (head === 1 || pose === 3)) eyes = 0; // Boom needs flat hair and room
  if (eyes === 3 && pose === 3) eyes = 0; // and UwU needs room
  if (wear === 2 && head === 1) eyes = 0; // only glasses go with ears, and they hide the eyes
  if (eyes > 3 && pose) eyes = 0; // tears, stickers and mufflers are for a Peek that just looks in
  return [pose, wear, head, eyes];
}

/**
 * A block is one drawing in a range of colour pairs. It has a range of numbers of its own, and those never move. Its
 * `parts` are positions in the lists of the set. When several blocks have the same parts, one with twice the `weight` comes
 * up twice as often. `colours` is the first pair, how many there are, and how many of those can be given by name.
 */
export const BLOCKS = [];
const everyColour = [0, COLOURS.length, LIGHT_PAIRS.length];
/** Adds a drawing to a set. It is known by its parts and by what else there is to see: a thing to wear, a
 * cat mouth, one of the later haircuts, tape, or how its hair is dyed. */
export const release = (set, parts, extra, weight, colours = everyColour) =>
  BLOCKS.push({ set, parts, extra, weight, colours });

const named = (...names) => ACCESSORIES.filter(({ name }) => names.includes(name));
const FIRST = ACCESSORIES.filter(({ set }) => !set);
const SMALL = FIRST.filter(({ wear }) => wear === 1);
const HATS = FIRST.filter((a) => a.wear === 2 && !a.over && a.name !== 'ninja');
const every = (list, run) => list.forEach((_, i) => run(i));
/** The two with a plant are as likely as one other thing. */
const weightOf = (name) => (/flower pot|plant/.test(name) ? 1 : 2);
const [{ POSES, WEAR, HEADS, EYES }] = SETS;
every(POSES, (pose) => every(WEAR, (wear) => every(HEADS, (head) => every(EYES, (eyes) => {
  const parts = [pose, wear, head, eyes];
  if (fitting(...parts).join() !== parts.join()) return;
  if (!wear) {
    release(1, parts, null, pose === 3 ? 2 : 8);
    if (!pose && !head && !eyes) release(1, parts, 'cat mouth', 2);
  }
  if (wear === 1) for (const { name } of SMALL) release(1, parts, name, 2);
  if (wear === 2 && !head) for (const { name } of HATS) release(1, parts, name, weightOf(name));
  if (wear === 2 && !head && eyes === 1) release(1, parts, 'ninja', 2);
  // Only shades fit when stepping in.
  if (wear === 2 && !eyes) for (const { name } of named('shades', pose === 3 ? '' : 'glasses3d')) release(1, parts, name, 2);
}))));

// Set 2: more things to wear, and dyed hair.
SETS.push(structuredClone(SETS[0]));
SETS[1].HEADS = [
  { name: 'Plain hair', chance: 840, stars: 0 },
  { name: 'Ears or a tuft', chance: 120, stars: 1 },
  { name: 'Dyed hair', chance: 40, stars: 2 },
];
every(POSES, (pose) => every(EYES, (eyes) => {
  if (pose === 3 && eyes > 1) return;
  const things = ACCESSORIES.filter(({ set }) => set === 2);
  for (const { name, wear } of things.filter(({ over }) => !over)) release(2, [pose, wear, 0, eyes], name, 2);
  if (pose === 3 || eyes) return;
  every(HEADS, (head) => {
    for (const { name } of things.filter(({ over }) => over)) release(2, [pose, 2, head, 0], name, 2);
  });
}));
for (const eyes of [0, 1, 3]) for (const { name, weight } of DYED) release(2, [0, 0, 2, eyes], name, weight);

// Set 3: more haircuts, tape in the hair, and tears, stickers and mufflers with everything that leaves the face free.
SETS.push(structuredClone(SETS[1]));
SETS[2].EYES.push({ name: 'Tears', chance: 11, stars: 3 }, { name: 'Cheek sticker', chance: 11, stars: 3 });
SETS[2].EYES.push(
  { name: 'Knitted muffler', chance: 11, stars: 1 },
  { name: 'Muffler up to the nose', chance: 8, stars: 1 },
  { name: 'Muffler with a hanging end', chance: 3, stars: 2 },
);
SETS[2].EYES[0].chance -= 44;
SETS[2].HEADS.push({ name: 'Tape in the hair', chance: 26, stars: 1 });
SETS[2].HEADS[0].chance -= 26;
// Tears with a crown or with dyed hair are Mythic. These two are a little rarer in return, so that Mythic stays at 5 in 1,000.
SETS[2].WEAR[0].chance += 5;
SETS[2].WEAR[2].chance -= 5;
SETS[2].POSES[0].chance += 1;
SETS[2].POSES[3].chance -= 1;
for (const eyes of [4, 5, 6, 7, 8]) {
  release(3, [0, 0, 0, eyes], null, 2);
  release(3, [0, 0, 1, eyes], null, 2);
  for (const { name, weight } of DYED) release(3, [0, 0, 2, eyes], name, weight);
  for (const wear of [1, 2]) {
    const things = ACCESSORIES.filter((a) => a.wear === wear && !a.over && a.name !== 'ninja');
    for (const { name } of things) release(3, [0, wear, 0, eyes], name, weightOf(name));
  }
}
// There are about half as many of these haircuts as there were, so with half the weight every one is about as likely.
release(3, [0, 0, 0, 0], 'more haircuts', 4);
release(3, [0, 0, 0, 0], 'more haircuts, cat mouth', 1);
release(3, [0, 0, 0, 1], 'more haircuts', 4);
for (const eyes of [0, 1, 3, 4, 5, 6, 7, 8]) for (const { name, weight } of TAPES) release(3, [0, 0, 3, eyes], name, weight);

export const RANKS = ['Common', 'Uncommon', 'Rare', 'Epic', 'Mythic'];
export const rankOfStars = (stars) => (stars > 4 ? 4 : stars > 2 ? 3 : stars);
