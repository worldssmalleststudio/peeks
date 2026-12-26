// Written by design/settle.mjs. Do not change it by hand.

/** The starting number. It goes in front of every text before hashing. */
export const SALT = 'v700160:';

export const PAIR_COUNT = 127;
/** Hair, face, ink, cheek and tongue. Each line has all the different colours, a space, and one character per pair
 * that says which one it takes, counting from the character 0. */
export const COLOURS = [
  'ff8468e5492fc9522f7e48285e3524d98a0055751c1f5b491f7d5c0f7c782f62d63f6fe8212c4f2c4a7c6c44cc4c2f70db3f6e2b2f3af0588e8c2f4ba63d9b3b3fa81b8fa83e8e415a6472b8336a14505cc3ddffffd3e0c4f0d6ded3ffffdac6ffe9a8bdefeaffd25effa6c9ffcb47cdbbff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  'fff3e4ffe9a8ffdac6ffd3e0ffc9a3c4f0d6c3ddffe6f4b4a8e6c4bdefeaded3ff2f62d6db3f6e1f7d5c6c44ccc9522f7e48280f7c78212c4f4c2f702b2f3a 0102130214502143241560107128012750713901256012:06136213:6405:0135:3429301265:09403130213:01:63190137012605320:98419;<=>?@ABCBDD',
  '472731411a243b1c242b1a232416223f291a222420161e2a16262e1226341920491d234d16142b191b352719472015333f1832191527441e392e152b34183c1c183f152a3f1d2a28232033381631141c2ec3ddffffd3e0c4f0d6ded3ffffdac6ffe9a8bdefeaffd25effa6c9ff8468ffcb47cdbbff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRSTUV',
  'ff86a0ff6b8e6087dfe36d90549c838f70d8d57b609c735b489b98565e797660925d6069 000101010100101111000000001000100000100010000100001010100100000100111010010000010101010100000100001000100011000010023456789:9;;',
  'ff5f866087dfe36d90549c838f70d8d57b609c735b489b98565e797660925d6069 00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001234567898::',
];

/** The row where the face starts, for each column. These are for a Peek that wears nothing.
 * After the space come the heights: each is this many rows further down. */
export const HAIRCUT_SHAPES = [
  '554444444455 012', '555443344555 012', '555544433334 012', '433334445555 012', '544333333445 012', '555432234555 012',
  '554433445544 012', '455445544554 012', '333345543333 012', '234444444432 012', '333344445555 012', '555544443333 012',
  '333333555555 012', '555555333333 012', '444432234444 012', '333444455566 01', '666555444333 01', '545454545454 012',
  '655544445556 012', '444556655444 01', '665544444444 01', '444444445566 01', '433455554334 012', '554455445544 012',
  '544455554445 012', '322233444555 012', '555444332223 012', '443333333344 0', '654433334456 012', '555666666555 01',
  '554433334455 012', '433344443334 0', '554444554444 012', '333455554333 012', '544433334445 0', '455544445554 012',
  '344455554443 012', '553333335555 012', '444333444555 012', '554455554455 012', '665433334566 01', '433455543344 012',
  '555433455543 012', '345554455543 012', '556644446655 01', '445566554433 01',
];

/** The same for heads that can wear glasses, without ears or tufts and with them. The last also wear nothing. */
export const HEAD_SHAPES = [
  [
    '665555555566', '666554455666', '666655544445', '544445556666', '655444444556', '666543345666',
    '665544556655', '566556655665', '444456654444', '345555555543', '444455556666', '666655554444',
    '444444666666', '666666444444', '555543345555',
  ],
  [
    '533555555335', '533355555555', '555555553335', '654333333456', '543345543345', '534555555435',
    '551155551155', '551155553355', '544554455445', '553553355355', '555552255555', '533355553335',
    '755433334557', '433345555555',
  ],
];

/** From this eared head on, the eyes stay below the ears. */
export const FIRST_HIGH_HEAD = 3;

/** Stepping in from the left, for the first 10 columns, without ears or tufts and with them. */
export const STEP_SHAPES = [
  ['4332222334', '4333333334', '4322223345'],
  ['3113331134', '2133333124', '3223223223', '3300330033', '4333123334', '3113333334', '3212222123'],
];

/** Under an accessory. */
export const CUTS = [
  '766555555667', '666665555555', '555555566666', '555566665555', '566556655665', '665566665566',
];

/** Eyes, gap, cheeks and mouth, for each choice of eyes. */
export const LOOKS = [
  '0001 0002 0003 0004 0010 0011 0012 0013 0014 0101 0103 0104 0110 0111 0113 0114 0201 0203 0204 0210 0211 0213 0214 1001 1002 1003 1004 1010 1011 1012 1013 1014 1101 1103 1104 1110 1111 1113 1114 1201 1203 1204 1210 1211 1213 1214 2001 2002 2003 2004 2010 2011 2012 2013 2014 2101 2103 2104 2110 2111 2113 2114 2201 2203 2204 2210 2211 2213 2214 3001 3002 3003 3004 3010 3011 3012 3013 3014 3101 3103 3104 3110 3111 3113 3114 6001 6003 6004 6011 6013 6014 0005 0006 0015 0016 0105 0106 0115 0116 1005 1006 1015 1016 1105 1106 1115 1116 2005 2006 2015 2016 2105 2106 2115 2116 3005 3006 3015 3016 3105 3106 3115 3116 6005 6006 6015 6016',
  '4101 4103 4104 4111 4113 4114 4201 4203 4204 4211 4213 4214 5101 5103 5104 5111 5113 5114 5201 5203 5204 5211 5213 5214',
  '7200',
  '8005 8006 8015 8016',
];

export interface Accessory {
  name: string;
  /** If it goes over the eyes: 1 for glasses with a crooked smile below, 2 for other glasses, 3 for an eye patch. */
  over?: number;
  picture: string;
  /** The picture for stepping in, if that is another one. */
  stepping?: string;
  /** For each variant, the tracks that give the letters their colours. */
  variants: readonly (readonly number[])[];
}
/** What a Peek can wear. A letter in the picture is a colour of its own, a dot shows what is below. */
export const ACCESSORIES: readonly Accessory[] = [
  {
    name: 'shades',
    over: 1,
    picture:
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      'aaaaaaaaaaaa' +
      '.abaa..abaa.' +
      '.aaca..aaca.' +
      '............' +
      '............' +
      '............',
    stepping:
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      'aaaaaaaaaa..' +
      '.aba..aba...' +
      '.aac..aac...' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[0, 1, 2]],
  },
  {
    name: 'glasses3d',
    over: 1,
    picture:
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      'aaaaaaaaaaaa' +
      'abbbaaaaccca' +
      'abbba..accca' +
      'aaaaa..aaaaa' +
      '............' +
      '............',
    variants: [[1, 3, 4]],
  },
  {
    name: 'ninja',
    picture:
      '............' +
      'aaaaaaaaaaaa' +
      'aaaaaaaaaaaa' +
      'bbbbbbbbbbbb' +
      'bbbbbbbbbbbb' +
      'aaaaaaaaaaaa' +
      'a..........a' +
      'a..........a' +
      'a..........a' +
      'aaaaaaaaaaaa' +
      'aaaaaaaaaaaa' +
      'aaaaaaaaaaaa',
    variants: [[5, 6], [5, 7], [5, 8]],
  },
  {
    name: 'bow',
    picture:
      '............' +
      '......aa.aa.' +
      '......aabaa.' +
      '......ab.ba.' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[6, 9], [7, 10], [8, 11]],
  },
  {
    name: 'flower',
    picture:
      '............' +
      '..a.........' +
      '.aba........' +
      '..a.........' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[6, 12], [7, 13], [8, 14]],
  },
  {
    name: 'sprout',
    picture:
      '............' +
      '...a...aa...' +
      '...aa.aa....' +
      '.....b......' +
      '.....b......' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[15, 16], [17, 18], [19, 20]],
  },
  {
    name: 'beanie',
    picture:
      '.....aa.....' +
      '...bbbbbb...' +
      '..bbbbbbbb..' +
      '.bbbbbbbbbb.' +
      '.cccccccccc.' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[1, 6, 21], [1, 7, 22], [1, 8, 23]],
  },
  {
    name: 'headband',
    picture:
      '............' +
      '............' +
      'aaaaaaaaaaaa' +
      'bbbbbbbbbbbb' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[24, 6], [25, 7], [26, 8]],
  },
  {
    name: 'party',
    picture:
      'aaaaabbaaaaa' +
      'aaaaaccaaaaa' +
      'aaaacddcaaaa' +
      'aaaaccccaaaa' +
      'aaaddccddaaa' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[27, 28, 29, 1], [27, 28, 30, 1], [27, 28, 31, 1]],
  },
  {
    name: 'chick',
    picture:
      'aaaaabbbaaaa' +
      'aaaaabcbdaaa' +
      'aababbbbbaaa' +
      'aabbeebbbaaa' +
      'aaabbbbbaaaa' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[27, 28, 0, 32, 33]],
  },
  {
    name: 'star',
    picture:
      'aaaaaaaabaaa' +
      'aaaaaaabbbaa' +
      'aaaaaabbbbba' +
      'aaaaaaabbbaa' +
      'aaaaaaababaa' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[27, 28], [34, 35], [36, 37]],
  },
  {
    name: 'crown',
    picture:
      '............' +
      '..a..aa..a..' +
      '..a..aa..a..' +
      '..aaabbaaa..' +
      '..cccccccc..' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[28, 6, 33], [28, 7, 33], [28, 8, 33]],
  },
  {
    name: 'wizard',
    picture:
      'aaaaaabbbaaa' +
      'aaaabbcbbaaa' +
      'aaabbbbbbaaa' +
      'aacccddcccaa' +
      'bbbbbbbbbbbb' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[38, 39, 28, 1], [40, 41, 28, 1], [42, 43, 28, 1]],
  },
  {
    name: 'halo',
    picture:
      '....aaaa....' +
      '..aa....aa..' +
      '....aaaa....' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[28]],
  },
  {
    name: 'flames',
    picture:
      '.....a......' +
      '...a.ba.a...' +
      '.a.babb.ba..' +
      '.babbbbabba.' +
      'acccccccccca' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[44, 32, 45], [46, 37, 1]],
  },
  {
    name: 'frog',
    picture:
      'abbbaaaabbba' +
      'abcdaaaadcba' +
      'bbbbbbbbbbbb' +
      'bbbbbbbbbbbb' +
      'beeeeeeeeeeb' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[47, 48, 1, 0, 49]],
  },
  {
    name: 'flowers',
    picture:
      'aaaaaaaaaaaa' +
      'aaaaaaaaaaaa' +
      'abaaacaaadaa' +
      'bebfcecfdedf' +
      'fbfffcfffdff' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[47, 29, 1, 50, 28, 48], [47, 1, 50, 29, 28, 48], [47, 50, 29, 1, 28, 48]],
  },
  {
    name: 'propeller',
    picture:
      'aabbbccdddaa' +
      'aaaaaccaaaaa' +
      'aaaeeddbbaaa' +
      'aaeeeddbbbaa' +
      'aeeeeddbbbba' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[51, 52, 53, 28, 30]],
  },
  {
    name: 'cowboy',
    picture:
      'aaabbaabbaaa' +
      'aaabbbbbbaaa' +
      'aaabbbbbbaaa' +
      'baaccccccaab' +
      'bbbbbbbbbbbb' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[54, 55, 56], [57, 58, 59]],
  },
  {
    name: 'tophat',
    picture:
      'aaabbbbbbaaa' +
      'aaabbbbbbaaa' +
      'aaabbbbbbaaa' +
      'aaaccccccaaa' +
      'abbbbbbbbbba' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[60, 0, 52], [60, 0, 30], [60, 0, 28]],
  },
  {
    name: 'cooking pot',
    picture:
      'aaaaaaaaaaaa' +
      'aaaabbbbaaaa' +
      'aaccdbbbccaa' +
      'aaaadbbbaaaa' +
      'aaaeeeeeeaaa' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[61, 62, 63, 64, 65], [51, 52, 0, 66, 67], [68, 46, 0, 69, 70]],
  },
  {
    name: 'saucepan',
    picture:
      'aaaaaaaaaaaa' +
      'aaaaaaaaaaaa' +
      'aaabcccaaaaa' +
      'aaabcccdddda' +
      'aaeeeeeeaaaa' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[61, 64, 62, 63, 65], [51, 66, 52, 0, 67], [68, 69, 46, 0, 70]],
  },
  {
    name: 'flower pot',
    picture:
      'aaaaaaaaaaaa' +
      'aaaabbbbaaaa' +
      'aaaacbbbaaaa' +
      'aaaacbbbaaaa' +
      'aaaddddddaaa' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[71, 72, 73, 74]],
  },
  {
    name: 'potted plant',
    picture:
      'aaaabbabbaaa' +
      'aaaaabcaaaaa' +
      'aaaddddddaaa' +
      'aaaaefffaaaa' +
      'aaaaefffaaaa' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[71, 48, 49, 74, 73, 72]],
  },
  {
    name: 'sock',
    picture:
      'aaaabbbbccaa' +
      'aaaacbbbccaa' +
      'aaaabbbaaaaa' +
      'aaaadddaaaaa' +
      'aaaabbbaaaaa' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[75, 1, 29, 29], [75, 1, 31, 45], [75, 1, 50, 32]],
  },
  {
    name: 'fried egg',
    picture:
      'aaaaaaaaaaaa' +
      'aaaaaaaaaaaa' +
      'aaabbbbbaaaa' +
      'aabbcddbbbba' +
      'abbbdddbbbaa' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[75, 1, 76, 77]],
  },
  {
    name: 'shoe',
    picture:
      'aaaaaaaaaaaa' +
      'aabbbaaaaaaa' +
      'aacccdcaaaaa' +
      'aaccccdcccaa' +
      'aaddddddddda' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[51, 67, 52, 1], [68, 70, 46, 1], [60, 78, 0, 1]],
  },
  {
    name: 'upside-down shoe',
    picture:
      'aaaaaaaaaaaa' +
      'aaabbbbbbbba' +
      'aaaccccbccca' +
      'aaaccccbaaaa' +
      'aaaddddaaaaa' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[51, 1, 52, 67], [68, 1, 46, 70], [60, 1, 0, 78]],
  },
  {
    name: 'traffic cone',
    picture:
      'aaaaabbaaaaa' +
      'aaaaabbaaaaa' +
      'aaaaccccaaaa' +
      'aaaabbbbaaaa' +
      'aaddddddddaa' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[79, 80, 1, 81]],
  },
  {
    name: 'cat',
    picture:
      'aaaaaaaaaaaa' +
      'abaaaaacaaca' +
      'baaaaaacccca' +
      'bacccbccdcda' +
      'acccbcccccca' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............' +
      '............',
    variants: [[82, 83, 84, 0], [85, 86, 87, 45], [88, 89, 90, 0]],
  },
];

/** The one that covers all but the eyes. */
export const NINJA = 2;

/** The colours of accessories, written like COLOURS. One without a space is the same for every pair. */
export const TRACKS = [
  '1b1726',
  'ffffff',
  '8da2c8',
  'ff3b3b',
  '2fa8ff',
  '5a35385325284b27283624262d1f2550371b2b31231c2a2f1c333517333c202c57252f5c1c1c311f253e312354281d3a50223a1f1d2b5629433a1d3041214623224a1b384a24382d2c2c3b461e391926354a4e625a4b5a4a5357514b625a4d525a514a48535c5a4b355a3f535a492f4c4462 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  '2f62d62fb8878b6bf0f0588eff9a2ee5492f 0000001000011101122130022224422245555455555555555554225445444555445224110004444211111111441545555552222444411114224514401425224',
  '2fb8878b6bf02f62d6ff9a2ef0588ee5492f 0000102001022202220300142224155353111531133333333334551551555300551555220004414522222223002353333135455555522224554325502551004',
  '8b6bf02fb8872f62d6ff9a2ee5492ff0588e 0000100001000000012230123134533450333503355555555154313553051133153135000034454100033002223555055353423555500334134505100511224',
  '284798287f65634da9a54169af6c2b9e372b 0000001000011101122130022224422245555455555555555554225445444555445224110004444211111111441545555552222444411114224514401425224',
  '287f65634da9284798af6c2ba541699e372b 0000102001022202220300142224155353111531133333333334551551555300551555220004414522222223002353333135455555522224554325502551004',
  '634da9287f65284798af6c2b9e372ba54169 0000100001000000012230123134533450333503355555555154313553051133153135000034454100033002223555055353423555500334134505100511224',
  'ffc83dffffff 0000000000000000000000000001100010000100000000000001000110111000110001000001111000000000110010000000000111100001001001100100001',
  'ffc83dffffff 0000000000000000000100000000000101000010011111111110000000000100000000000000000000000001000101111010000000000000000100000000000',
  'ffc83dffffff 0000000000000000000010001010011000111001100000000000101001000011001010000010000000011000001000000101001000000110010000000000000',
  '7bd88fffc83d 0000000000011111111110011111111111111111111111111111111111111111111111000001111100011111111111111111111111111111111000000000000',
  '3e9e5ce09a12 0000000000011111111110011111111111111111111111111111111111111111111111000001111100011111111111111111111111111111111000000000000',
  'ff9ec0ffc83d 0000000000000000000000000000000000000000000000000000000000000000000000111110000011100000000000000000000000000000000111111101001',
  'd65a8ae09a12 0000000000000000000000000000000000000000000000000000000000000000000000111110000011100000000000000000000000000000000111111101001',
  'ffffffff9ec0 0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111100100001',
  'c9d2e3d65a8a 0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111100100001',
  '294da4298a6b6b53b7b44570bf752bac3b2c 0000001000011101122130022224422245555455555555555554225445444555445224110004444211111111441545555552222444411114224514401425224',
  '298a6b6b53b7294da4bf752bb44570ac3b2c 0000102001022202220300142224155353111531133333333334551551555300551555220004414522222223002353333135455555522224554325502551004',
  '6b53b7298a6b294da4bf752bac3b2cb44570 0000100001000000012230123134533450333503355555555154313553051133153135000034454100033002223555055353423555500334134505100511224',
  '8ca8e88cd7bdbfadf6f6a3c0ffc78cf09a8c 0000001000011101122130022224422245555455555555555554225445444555445224110004444211111111441545555552222444411114224514401425224',
  '8cd7bdbfadf68ca8e8ffc78cf6a3c0f09a8c 0000102001022202220300142224155353111531133333333334551551555300551555220004414522222223002353333135455555522224554325502551004',
  'bfadf68cd7bd8ca8e8ffc78cf09a8cf6a3c0 0000100001000000012230123134533450333503355555555154313553051133153135000034454100033002223555055353423555500334134505100511224',
  'ff8468e5492fc9522f7e48285e3524d98a0055751c1f5b491f7d5c0f7c782f62d63f6fe8212c4f2c4a7c6c44cc4c2f70db3f6e2b2f3af0588e8c2f4ba63d9b3b3fa81b8fa83e8e415a6472b8336a14505cc3ddffffd3e0c4f0d6ded3ffffdac6ffe9a8bdefeaffe6a6ffa6c9ffe299cdbbff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  'ffc83d',
  'ff7eb0',
  '3f8cff',
  '2fb887',
  'ff9a2e',
  'e09a12',
  'ff8468e5492fc9522f7e48285e3524d98a0055751c1f5b491f7d5c0f7c782f62d63f6fe8212c4f2c4a7c6c44cc4c2f70db3f6e2b2f3af0588e8c2f4ba63d9b3b3fa81b8fa83e8e415a6472b8336a14505cc3ddffffe6edc4f0d6ded3ffffeadffff2cfbdefeaffd25effcee1ffcb47cdbbff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  'ff9ec0',
  'ff8468e5492fc9522f7e48285e3524d98a0055751c1f5b491f7d5c0f7c782f62d63f6fe8212c4f2c4a7c6c44cc4c2f70db3f6e2b2f3af0588e8c2f4ba63d9b3b3fa81b8fa83e8e415a6472b8336a14505cdeecffffd3e0c4f0d6ece6ffffdac6ffe9a8bdefeaffd25effa6c9ffcb47e3d9ff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  '7fd3ff',
  'ff8468e5492fc9522fb89a885e3524d98a00a1b38283a49a1f7d5c0f7c788ca8e83f6fe8212c4f8a9bb6ae98e24c2f70db3f6e2b2f3af0588ebf8c9cce94c89395cf1b8fa83e8e41a4a9b1d78ead7d9ea5c3ddffffd3e0c4f0d6ded3ffffdac6ffe9a8bdefeaffd25effa6c9ffcb47cdbbff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  '5b3fd6',
  'ff8468e5492fc9522f7e4828a68f86d98a0055751c83a49a1f7d5c0f7c782f62d63f6fe8848a9e8a9bb66c44cc9c8cb0db3f6e8a8c92f0588ebf8c9ca63d9b9395cf1b8fa83e8e415a6472b8336a7d9ea5c3ddffffd3e0c4f0d6ded3ffffdac6ffe9a8bdefeaffd25effa6c9ffcb47cdbbff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  '27315f',
  'ff8468e5492fc9522fb89a88a68f86d98a0055751c83a49a1f7d5c0f7c782f62d63f6fe8212c4f8a9bb6ae98e29c8cb0db3f6e2b2f3af0588ebf8c9ca63d9b9395cf1b8fa83e8e41a4a9b1b8336a7d9ea5c3ddffffd3e0c4f0d6ded3ffffdac6ffe9a8bdefeaffd25effa6c9ffcb47cdbbff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  '8e2f5c',
  'f2542d',
  'ffd84d',
  '2f7bff',
  'ff8468e5492fc9522f7e48285e3524d98a0055751c1f5b491f7d5c0f7c782f62d63f6fe8212c4f2c4a7c6c44cc4c2f70db3f6e2b2f3af0588e8c2f4ba63d9b3b3fa81b8fa894c0965a6472b8336a14505cc3ddffffd3e0c4f0d6ded3ffffdac6ffe9a8bdefeaffd25effa6c9ffcb47cdbbff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  '6cc24a',
  '3f8f34',
  '8b6bf0',
  'ff8468f09a8ce19f8c7e48285e3524d98a0055751c1f5b491f7d5c0f7c782f62d63f6fe8212c4f2c4a7c6c44cc4c2f70eb95af2b2f3af0588e8c2f4ba63d9b3b3fa81b8fa83e8e415a6472d78ead14505cc3ddffffd3e0c4f0d6ded3ffffdac6ffe9a8bdefeaffd25effa6c9ffcb47cdbbff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  'e5383b',
  '8d97ab',
  'ff8468f09a8ce19f8cb89a88a68f86d98a0055751c1f5b491f7d5c0f7c782f62d63f6fe8212c4f2c4a7c6c44cc4c2f70db3f6e2b2f3af0588ebf8c9ca63d9b3b3fa81b8fa83e8e415a6472b8336a14505cc3ddffffd3e0c4f0d6ded3ffffdac6ffe9a8bdefeaffd25effa6c9ffcb47cdbbff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  '9a5b2e',
  '6e3d1c',
  'ff8468e5492fc9522f7e4828a68f86d98a0055751c83a49a1f7d5c0f7c782f62d63f6fe8848a9e8a9bb66c44cc9c8cb0db3f6e8a8c92f0588ebf8c9ca63d9b3b3fa81b8fa894c0965a6472b8336a7d9ea5c3ddffffd3e0c4f0d6ded3ffffdac6ffe9a8bdefeaffd25effa6c9ffcb47cdbbff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  '3a3340',
  'c9d2e3',
  'ff8468e5492fc9522f7e4828a68f86d98a0055751c83a49a1f7d5c0f7c782f62d63f6fe8848a9e2c4a7c6c44cc4c2f70db3f6e8a8c92f0588e8c2f4ba63d9b3b3fa81b8fa83e8e415a6472b8336a14505cc3ddffffd3e0c4f0d6ded3ffffdac6ffe9a8bdefeaffd25effa6c9ffcb47cdbbff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  'ff8468e5492fc9522f7e48285e3524d98a0055751c1f5b491f7d5c0f7c782f62d63f6fe8212c4f2c4a7c6c44cc4c2f70db3f6e2b2f3af0588e8c2f4ba63d9b3b3fa81b8fa83e8e415a6472b8336a14505cc3ddffffd3e0def6e8ded3ffffdac6ffe9a8bdefeaffd25effcee1ffcb47e3d9ff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  'a9b4c6',
  '4a5368',
  'e6ecf5',
  '6f7b91',
  'ff9c94',
  'a81f2b',
  'ff8468e5492fc9522f7e48285e3524d98a0055751c1f5b491f7d5c0f7c788ca8e895aff2212c4f2c4a7c6c44cc4c2f70db3f6e2b2f3af0588e8c2f4ba63d9b3b3fa81b8fa83e8e415a6472b8336a14505cc3ddffffd3e0c4f0d6ded3ffffdac6ffe9a8bdefeaffd25effa6c9ffcb47cdbbff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  'a9ccff',
  '1c4fb0',
  'ffbbabf09a8ce19f8c7e48285e3524eabe7255751c1f5b491f7d5c0f7c782f62d63f6fe8212c4f2c4a7c6c44cc4c2f70eb95af2b2f3af0588e8c2f4ba63d9b3b3fa81b8fa83e8e415a6472b8336a14505cc3ddffffd3e0c4f0d6ded3ffffdac6ffe9a8bdefeaffd25effa6c9ffcb47cdbbff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  'd9703f',
  'f4a070',
  'a84e28',
  'ff8468e5492fc9522f7e48285e3524d98a0055751c1f5b491f7d5c0f7c782f62d63f6fe8212c4f2c4a7c6c44cc4c2f70db3f6e2b2f3af0588e8c2f4ba63d9b3b3fa81b8fa83e8e415a6472b8336a14505cdeecffffe6edc4f0d6ece6ffffeadffff2cfdaf6f3ffd25effa6c9ffcb47cdbbff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  'ffe08a',
  'ffc21f',
  '0e0b15',
  'ffbbabf09a8cc9522f7e48285e3524eabe7255751c1f5b491f7d5c0f7c782f62d63f6fe8212c4f2c4a7c6c44cc4c2f70db3f6e2b2f3af0588e8c2f4ba63d9b3b3fa81b8fa83e8e415a6472b8336a14505cc3ddffffd3e0c4f0d6ded3ffffdac6ffe9a8bdefeaffd25effa6c9ffcb47cdbbff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  'ff7a1a',
  'd95b05',
  'ffbbabe5492fc9522f7e48285e3524d98a0055751c1f5b491f7d5c0f7c782f62d63f6fe8212c4f2c4a7c6c44cc4c2f70db3f6e2b2f3af0588e8c2f4ba63d9b3b3fa81b8fa83e8e415a6472b8336a14505cc3ddffffd3e0c4f0d6ded3ffffdac6ffe9a8bdefeaffe6a6ffa6c9ffe299cdbbff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  'd9731a',
  'ff9a3d',
  'ff8468e5492fc9522fb89a88a68f86d98a0055751c83a49a83b7a50f7c782f62d63f6fe8848a9e8a9bb66c44cc9c8cb0db3f6e8a8c92f0588ebf8c9ca63d9b9395cf1b8fa894c096a4a9b1b8336a7d9ea5c3ddffffd3e0c4f0d6ded3ffffdac6ffe9a8bdefeaffd25effa6c9ffcb47cdbbff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  '332e40',
  '4a4458',
  'ff8468e5492fc9522f7e48285e3524d98a0055751c1f5b491f7d5c0f7c782f62d63f6fe8212c4f2c4a7c6c44cc4c2f70db3f6e2b2f3af0588e8c2f4ba63d9b3b3fa81b8fa83e8e415a6472b8336a14505cdeecffffe6eddef6e8ece6ffffeadffff2cfdaf6f3ffd25effa6c9ffcb47cdbbff 001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU',
  'd8d2c4',
  'f4f1ea',
];

/** How many sets of designs there are. */
export const NEWEST_SET = 2;

/** How many different Peeks there are. */
export const PEEK_COUNT = 53211095;

/** For each set, the chances of every pose, wear, head and eyes, out of 1,000. */
export const CHANCES = [
  [[907, 45, 45, 3], [845, 120, 35], [840, 160], [879, 100, 1, 20]],
  [[907, 45, 45, 3], [845, 120, 35], [840, 160], [879, 100, 1, 20]],
];

/** A block is one drawing in a range of colour pairs. They are in the order of their numbers.
 * One digit per block for its pose, wear, head and eyes. */
export const BLOCK_PARTS = [
  '000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000011111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111222222222222222222222222222222222222222222222222222222222222222222222222222222222222222222223333333333333333333333333333333333333333333333333000000000000000000000000111111111111111111111111222222222222222222222222333333333333',
  '000000001111111111111111111111111111111122222222222222222222222222222222222222222222222222222222200011111111111111111111111111111111222222222222222222222222222222222222222222222222222222222000111111111111111111111111111111112222222222222222222222222222222222222222222222222222222220000111111111111111122222222222222222222222222222112222112222112222112222112222112222112222112222112222112222112222112222112222112222',
  '000001110000000000000000000000000000000000000000000000000000000000000000000000000000000000000001111100000000000000000000000000000000000000000000000000000000000000000000000000000000000000011111000000000000000000000000000000000000000000000000000000000000000000000000000000000000000110011000000000000000000000000000000000000000000001000000000000000000000000000000000000000000000000000000000000000000000000000000000000',
  '001230130000000011111111222222223333333300000000000000011111111111111222222222222233333333333330001300000000111111112222222233333333000000000000000111111111111112222222222222333333333333300013000000001111111122222222333333330000000000000001111111111111122222222222223333333333333000101000000001111111100000000000000111111111111110000000111111222222333333000000111111222222333333000000111111222222333333000000111111',
];

/** One character per block for its accessory, counting from the character 0. A dash is nothing, a dot is a cat mouth. */
export const BLOCK_ACCESSORIES =
  '-.------3456789:3456789:3456789:3456789:;<=>?@ABCDEFG01;<=>?@ABCDEFG2;<=>?@ABCDEFG;<=>?@ABCDEFG01---3456789:3456789:3456789:3456789:;<=>?@ABCDEFG01;<=>?@ABCDEFG2;<=>?@ABCDEFG;<=>?@ABCDEFG01---3456789:3456789:3456789:3456789:;<=>?@ABCDEFG01;<=>?@ABCDEFG2;<=>?@ABCDEFG;<=>?@ABCDEFG01----3456789:3456789:;<=>?@ABCDEFG0;<=>?@ABCDEFG20HIJKLMHIJKLMHIJKLMHIJKLMHIJKLMHIJKLMHIJKLMHIJKLMHIJKLMHIJKLMHIJKLMHIJKLMHIJKLMHIJKLM';

/** When blocks have the same parts, one with twice the weight comes up twice as often. */
export const BLOCK_WEIGHTS =
  '828888882222222222222222222222222222222222222222222112222222222222112222222222221122222222222112288822222222222222222222222222222222222222222221122222222222221122222222222211222222222221122888222222222222222222222222222222222222222222211222222222222211222222222222112222222222211222222222222222222222222222222222112222222222221122222222222222222222222222222222222222222222222222222222222222222222222222222222222222';

/** The stars of every Peek in a block. */
export const BLOCK_STARS =
  '001521231111111122222222666666663333333333333333333333344444444444444888888888888855555555555554423422222222333333337777777744444444444444444444444555555555555559999999999999666666666666655234222222223333333377777777444444444444444444444445555555555555599999999999996666666666666555667666666667777777788888888888888999999999999999113333224444668888335555224444335555779999446666224444335555779999446666668888779999';

/** The number of faces of each block. */
export const BLOCK_FACES = [
  11193, 2988, 2952, 96, 332, 5334, 1008, 168, 2286, 2286, 2286, 2286, 2286, 2286, 762, 2286, 432, 432, 432, 432,
  432, 432, 144, 432, 18, 18, 18, 18, 18, 18, 6, 18, 72, 72, 72, 72, 72, 72, 24, 72,
  2286, 2286, 762, 1524, 762, 2286, 762, 1524, 2286, 2286, 2286, 762, 762, 135, 135, 432, 432, 144, 288, 144,
  432, 144, 288, 432, 432, 432, 144, 144, 12, 18, 18, 6, 12, 6, 18, 6, 12, 18, 18, 18,
  6, 6, 72, 72, 24, 48, 24, 72, 24, 48, 72, 72, 72, 24, 24, 126, 126, 10668, 2016, 336,
  4572, 4572, 4572, 4572, 4572, 4572, 1524, 4572, 864, 864, 864, 864, 864, 864, 288, 864, 36, 36, 36, 36,
  36, 36, 12, 36, 144, 144, 144, 144, 144, 144, 48, 144, 4572, 4572, 1524, 3048, 1524, 4572, 1524, 3048,
  4572, 4572, 4572, 1524, 1524, 270, 270, 864, 864, 288, 576, 288, 864, 288, 576, 864, 864, 864, 288, 288,
  24, 36, 36, 12, 24, 12, 36, 12, 24, 36, 36, 36, 12, 12, 144, 144, 48, 96, 48, 144,
  48, 96, 144, 144, 144, 48, 48, 252, 252, 5334, 1008, 168, 2286, 2286, 2286, 2286, 2286, 2286, 762, 2286,
  432, 432, 432, 432, 432, 432, 144, 432, 18, 18, 18, 18, 18, 18, 6, 18, 72, 72, 72, 72,
  72, 72, 24, 72, 2286, 2286, 762, 1524, 762, 2286, 762, 1524, 2286, 2286, 2286, 762, 762, 135, 135, 432,
  432, 144, 288, 144, 432, 144, 288, 432, 432, 432, 144, 144, 12, 18, 18, 6, 12, 6, 18, 6,
  12, 18, 18, 18, 6, 6, 72, 72, 24, 48, 24, 72, 24, 48, 72, 72, 72, 24, 24, 126,
  126, 432, 288, 1008, 672, 4680, 4680, 4680, 4680, 4680, 4680, 1560, 4680, 1728, 1728, 1728, 1728, 1728, 1728, 576,
  1728, 4680, 4680, 1560, 3120, 1560, 4680, 1560, 3120, 4680, 4680, 4680, 1560, 1560, 108, 1728, 1728, 576, 1152, 576,
  1728, 576, 1152, 1728, 1728, 1728, 576, 576, 48, 252, 2286, 762, 2286, 2286, 762, 2286, 432, 144, 432, 432,
  144, 432, 18, 6, 18, 18, 6, 18, 72, 24, 72, 72, 24, 72, 4572, 1524, 4572, 4572, 1524, 4572,
  864, 288, 864, 864, 288, 864, 36, 12, 36, 36, 12, 36, 144, 48, 144, 144, 48, 144, 2286, 762,
  2286, 2286, 762, 2286, 432, 144, 432, 432, 144, 432, 18, 6, 18, 18, 6, 18, 72, 24, 72, 72,
  24, 72, 4680, 1560, 4680, 4680, 1560, 4680, 1728, 576, 1728, 1728, 576, 1728,
];

/** How many blocks in a row have this set, this first pair, this many pairs, and this many that can be given by name. */
export const BLOCK_RUNS = [
  [330, 1, 0, 127, 115],
  [84, 2, 0, 127, 115],
] as const;

/** One choice for a part of a Peek. */
export interface Part {
  /** For people to read. It may be renamed, so compare positions in the lists, not names. */
  readonly name: string;
  /** Chances out of 1,000 that a text rolls it. A few combinations do not exist, and then one part gives way. */
  readonly chance: number;
  /** What it adds to the stars of a Peek. */
  readonly stars: number;
}
/** Which way a Peek looks in. */
export const POSES: readonly Part[] = [
  { name: 'Front', chance: 907, stars: 0 },
  { name: 'Turned', chance: 45, stars: 1 },
  { name: 'Hanging', chance: 45, stars: 1 },
  { name: 'Stepping in', chance: 3, stars: 5 },
];

/** How special the thing is that a Peek wears. */
export const WEAR: readonly Part[] = [
  { name: 'Nothing', chance: 845, stars: 0 },
  { name: 'Something small', chance: 120, stars: 1 },
  { name: 'Something special', chance: 35, stars: 3 },
];

/** The kinds of head. */
export const HEADS: readonly Part[] = [
  { name: 'Plain hair', chance: 840, stars: 0 },
  { name: 'Ears or a tuft', chance: 160, stars: 1 },
];

/** The kinds of eyes. */
export const EYES: readonly Part[] = [
  { name: 'Both open', chance: 879, stars: 0 },
  { name: 'Wink or twitch', chance: 100, stars: 1 },
  { name: 'Boom', chance: 1, stars: 5 },
  { name: 'UwU', chance: 20, stars: 2 },
];

/** How rare a Peek is. */
export interface Rank {
  /** For people to read. It may be renamed, so compare positions in `RANKS`, not names. */
  readonly name: string;
  /** Chances out of 1,000 that a text gets this rank. */
  readonly chance: number;
  /** How many Peeks of this rank can be given out: every face in every light colour pair. */
  readonly room: number;
}
/** The ranks, from the most common to the rarest. */
export const RANKS: readonly Rank[] = [
  { name: 'Common', chance: 565.8901794, room: 1630815 },
  { name: 'Uncommon', chance: 267.960452, room: 2880750 },
  { name: 'Rare', chance: 112.439612, room: 8142230 },
  { name: 'Epic', chance: 48.5621802, room: 11826600 },
  { name: 'Mythic', chance: 5.1475764, room: 14236080 },
];

/** A walk goes over all Peeks of one set, rank and range of colours. Every step changes the face and the hair.
 * The numbers are: set, rank, firstPair, pairs, pairStep, faces, faceStep. */
export const WALKS = [
  [1, 0, 0, 115, 96, 14181, 8764],
  [1, 1, 0, 115, 96, 25050, 15487],
  [1, 2, 0, 115, 96, 70802, 43759],
  [1, 3, 0, 115, 96, 102840, 63559],
  [1, 4, 0, 115, 96, 123792, 76511],
  [2, 1, 0, 115, 96, 3048, 1885],
  [2, 2, 0, 115, 96, 9720, 6007],
  [2, 3, 0, 115, 96, 34032, 21035],
  [2, 4, 0, 115, 96, 35520, 21953],
] as const;

/** For each set, how many of every 10,000 ids that count up get each rank. */
export const QUOTAS = [
  [5659, 2680, 1124, 486, 51],
  [5659, 2680, 1124, 486, 51],
];
