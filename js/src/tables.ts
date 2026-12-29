// Written by design/settle.mjs. Do not change it by hand.

/** The starting number. It goes in front of every text before hashing. */
export const SALT = 'peeks 14514:';

/** Every colour of a face, six digits each. The first ones go with warm cheeks. */
export const FACES =
  'ffd8ccffd3e0fec69dfff4e5ffe9a8bdefeafff06af0f6ffc2edcbc2daffe6f4b499dbfedcd3fff2bcff2f62d6db3f6e1f7d5c6c44ccc9522f7e48280f7c78212c4f4c2f702b2f3a';

/** How many of those that are. */
export const WARM_FACES = 3;

/** Every hair colour with its faces: one character each, counting from the character A. A dash is for dark faces. */
export const HAIRS =
  'ff8468DEe5492fDAEFBGH824b27DACEIFBGH5e3524DACEIFJBKGLHd98a00DEH58751dDAEIFKGH1f5b49DACEIFKGH1f7d5cDAEIFBKGH0f7c78DAEIFJKGH2f62d6DAEIFJMBGLH1e294dDACEIFJMBKGLNH1e497aDACEIFJMBKGLH5a40ecDAEIFJMBGNH4c3073DACEIFJMBKGLNHe52561DAEFJMBGH2b2f3aDACEIFJMBKGLNHf0588eDEBH8a2b48DACEFJMBGNHa229abDAEFJMBGNH3b3fa8DAEIFJMBKGLNH1b8fa8DEFBKGH3e8e41DAEIKGH5a6472DAEIFJMBKGLNHb8336aDAEFJMBGNH14505cDACEIFJBKGLHb3300cDACEFJBGHc81e33DACEFJMBGH86101fDACEIFJMBGNH5a0f3cDACEIFJMBGLNH7d1a78DAEIFJMBGNHd130aeDAEFMBGH691da7DAEIFJMBGLNH9b45e4DEFMBGH1c1a85DACEIFJMBKGLNH0a6a9cDAEIFJMBKGLH054c1eDACEIFKGH2e6b30DACEIKGH381046DACEIFJMBKGLNHc3ddff-Offd3e0-Pc4f0d6-Qded3ff-Rffdac6-Sffe9a8-Tbdefea-Uffd25e-Vffa6c9-Wff8468-Vffcb47-Xcdbbff-X';

/** The colours of small things, six digits each. */
export const ACCENTS = 'e5492f2f62d62fb887f0588e8b6bf0ff9a2e';

/** The row where the face starts, for each column of the left half. Any half goes with any mirrored one that ends within a row of it. */
export const HALVES =
  '666655777766665544433344533455555444334455345554456665544566554433567776' +
  '655677665566776677335533443333446644455566466554553355557755566677577665' +
  '665433776544777654777774876655333663444774663366774477654365566556677667';

/** The same for heads with ears or a tuft. */
export const EARED_HEADS =
  '533555555335533355555555555555553335654333333456543345543345534555555435' +
  '551155551155551155553355544554455445553553355355555552255555533355553335' +
  '755433334557433345555555';

/** From this eared head on, the eyes stay below the ears. */
export const FIRST_HIGH_HEAD = 3;

/** Stepping in from the left, for the first 10 columns, without ears or tufts and with them. */
export const STEP_SHAPES = [
  '433222233443333333344322223345',
  '3113331134213333312432232232233300330033433312333431133333343212222123',
];

/** The same for hair under a hat, around tape, and with a dye. */
export const CUT_HALVES = '566666766665566555555665665655755666665566766556';

/** The same for hair under the edge of a hood. */
export const FRINGE_HALVES = '666666666656665666665656';

/** Eyes, gap, cheeks and mouth, for each choice of eyes.
 * Ones that differ only in the mouth are together: the digits after the third are all mouths. */
export const LOOKS = [
  '0001234 00101234 010134 0110134 020134 0210134 1001234 10101234 110134 1110134 120134 1210134 2001234 20101234 210134 2110134 220134 2210134 3001234 30101234 310134 3110134 600134 601134 00056 00156 01056 01156 10056 10156 11056 11156 20056 20156 21056 21156 30056 30156 31056 31156 02056 02156 12056 12156 22056 22156 60056 60156',
  '410134 411134 420134 421134 510134 511134 520134 521134 41056 41156 42056 42156 51056 51156 52056 52156',
  '7200',
  '80056 80156',
];

/** What a Peek can wear. */
export const ACCESSORY_NAMES = [
  'shades', 'glasses3d', 'ninja', 'bow', 'flower', 'sprout',
  'beanie', 'headband', 'party', 'chick', 'star', 'crown',
  'wizard', 'halo', 'flames', 'frog', 'flowers', 'propeller',
  'cowboy', 'tophat', 'cooking pot', 'saucepan', 'flower pot', 'potted plant',
  'sock', 'fried egg', 'shoe', 'upside-down shoe', 'traffic cone', 'cat',
  'classic shades', 'aviators', 'round glasses', 'ski goggles', 'patch', 'shark hood',
  'dino hood', 'bunny hood', 'bear hood', 'cat hood', 'fox hood', 'ghost',
];

/** One character for each of them: how many variants it has. */
export const VARIANTS =
  '113333333133312131233311313313666624444446';

/** One digit for each: if it goes over the eyes. 1 is glasses with a crooked smile below, 2 other glasses, 3 an eye patch, 4 a hood, 5 a ghost. */
export const OVER =
  '110000000000000000000000000000222234444445';

/** Their pictures, with a space between them. The rows have a slash between them, and nothing that is empty at the end. A
 * digit is a colour, in base 16, and a dot shows what is below. After a line comes the picture for stepping in, if that is
 * another one. */
export const PICTURES =
  '//////555555555555/.5655..5655/.5575..5575|/////5555555555/.565..565/.557..557' +
  ' //////555555555555/566655557775/56665..57775/55555..55555' +
  ' /555555555555/555555555555/666666666666/666666666666/555555555555/5..........5/5..........5/5..........5/555555555555/555555555555/555555555555' +
  ' /......55.55/......55655/......56.65' +
  ' /..5/.565/..5' +
  ' /...5...55/...55.55/.....6/.....6' +
  ' .....55/...666666/..66666666/.6666666666/.7777777777' +
  ' //555555555555/666666666666' +
  ' .....66/.....77/....7887/....7777/...887788' +
  ' .....666/.....6768/..6.66666/..6699666/...66666' +
  ' ........6/.......666/......66666/.......666/.......6.6' +
  ' /..5..55..5/..5..55..5/..55566555/..77777777' +
  ' ......666/....66766/...666666/..77788777/666666666666' +
  ' ....5555/..55....55/....5555' +
  ' .....5/...5.65.5/.5.6566.65/.6566665665/577777777775' +
  ' .666....666/.678....876/666666666666/666666666666/699999999996' +
  ' //.6...7...8/696a797a898a/a6aaa7aaa8aa' +
  ' ..66677888/.....77/...998866/..99988666/.9999886666' +
  ' ...66..66/...666666/...666666/6..777777..6/666666666666' +
  ' ...666666/...666666/...666666/...777777/.6666666666' +
  ' /....6666/..77866677/....8666/...999999' +
  ' //...6777/...67778888/..999999' +
  ' /....6666/....7666/....7666/...888888' +
  ' ....66.66/.....67/...888888/....9aaa/....9aaa' +
  ' ....666677/....766677/....666/....888/....666' +
  ' //...66666/..667886666/.666888666' +
  ' /..666/..77787/..77778777/..888888888' +
  ' /...66666666/...77776777/...77776/...8888' +
  ' .....66/.....66/....7777/....6666/..88888888' +
  ' /.6.....7..7/6......7777/6.777677878/.7776777777' +
  ' //////555555555555/56555..56555/.5555..5555/..55....55' +
  ' //////.5555665555/57555..57555/55555..55555/.555....555' +
  ' //////.555....555/565557756555/55555..55555/.555....555' +
  ' //////555555555555/566777788885/569777788885/.5555..5555' +
  ' ///55/..55/....55.....5/..6...55555/..78..55555/.......555' +
  ' 666666556666/666665556666/655555555556/657555555756/585858858585/5..........5/5..........5/5..........5/5..........5/5..........5/5..........5/5..........5' +
  ' 676667766676/677677776776/655555555556/658855558856/555555555555/5..........5/5..........5/5..........5/5..........5/5..........5/5..........5/5..........5' +
  ' 665566665566/665766667566/655755557556/555555555555/555555555555/5..........5/5..........5/5..........5/5..........5/5..........5/5..........5/5..........5' +
  ' 655566665556/577566665775/555555555555/555855558555/555558855555/5..........5/5..........5/5..........5/5..........5/5..........5/5..........5/5..........5' +
  ' 656666666656/655666666556/657558855756/555558855555/555555555555/5..........5/5..........5/5..........5/5..........5/5..........5/5..........5/5..........5' +
  ' 656666666656/655666666556/557555555755/555855558555/577758857775/5..........5/5..........5/5..........5/5..........5/5..........5/5..........5/5..........5' +
  ' /....5555/..55555555/.5555555555/.5555555555/.5555555555/.5555555555/.5555555555/.5555555555/.5555555555/.5555555555/.6786776876';

/** For each, the rules that give its colours, with a comma between them. See colours.ts. */
export const COLOUR_RULES =
  'K W 8da2c8' +
  ',W ff3b3b 2fa8ff' +
  ',HK72 A' +
  ',A AK35' +
  ',A |ffc83dffc83dffc83dffc83dffc83dffffff' +
  ',G!7bd88f014>@BIJNPVWXYZ[\\]^_`a/ff9ec0!ffc83d@BNPVWXYZ[\\^a/W!ff9ec0VWXY\\a e09a12!3e9e5c014>@BIJNPVWXYZ[\\]^_`a/d65a8a!e09a12@BNPVWXYZ[\\^a/c9d2e3!d65a8aVWXY\\a' +
  ',W A AK28' +
  ',AW45 A' +
  ',+]` G ff7eb0/3f8cff/2fb887 W' +
  ',+]` G K ff9a2e e09a12' +
  ',+]`/+WZ[^/+VYa G/ff9ec0/7fd3ff' +
  ',G A e09a12' +
  ',+2569;<ABCFGHIJMORT/+36:;=?ACHKLMOQSU/+236;<=ABCFHIJKMORST 5b3fd6/27315f/8e2f5c G W' +
  ',G' +
  ',f2542d/2f7bff ff9a2e/7fd3ff ffd84d/W' +
  ',+E 6cc24a W K 3f8f34' +
  ',+E ff7eb0/W/8b6bf0 W/8b6bf0/ff7eb0 8b6bf0/ff7eb0/W G 6cc24a' +
  ',+1>GIJ e5383b 8d97ab G 3f8cff' +
  ',+1235AI/+36:;=?AEHLTU 9a5b2e/3a3340 6e3d1c/c9d2e3' +
  ',+36:?LQSU K e5383b/3f8cff/G' +
  ',+X^a/+1>GIJ/+9 a9b4c6/e5383b/2f7bff 4a5368/K/K e6ecf5/ff9c94/a9ccff 6f7b91/a81f2b/1c4fb0' +
  ',+X^a/+1>GIJ/+9 e6ecf5/ff9c94/a9ccff a9b4c6/e5383b/2f7bff 4a5368/K/K 6f7b91/a81f2b/1c4fb0' +
  ',+014_ d9703f f4a070 a84e28' +
  ',+014_ 6cc24a 3f8f34 a84e28 f4a070 d9703f' +
  ',+VWYZ[\\ W ff7eb0/2fb887/8b6bf0 ff7eb0/ffd84d/ff9a2e' +
  ',+VWYZ[\\ W ffe08a ffc21f' +
  ',+1>GIJ/+9/+36:?LQSU a81f2b/1c4fb0/0e0b15 e5383b/2f7bff/K W' +
  ',+1>GIJ/+9/+36:?LQSU W e5383b/2f7bff/K a81f2b/1c4fb0/0e0b15' +
  ',+014_ ff7a1a W d95b05' +
  ',+0]_`/+367:;=?ACEFHLTU/+VWXYZ[\\ d9731a/332e40/d8d2c4 ff9a3d/4a4458/f4f1ea K/ffd84d/K' +
  ',K~/6b3f22~/1c2f6b~/b3202c~/1f5b49~/4c2f70~ W~K' +
  ',6b3f22~/27315f~/1f5b49~/4c2f70~/2b2f3a~/a63a1e~ 432822~/1e2143~/1a3837~/32204c~/20202f~/64261f~ W~K' +
  ',2f62d6~/1f7d5c~/6c44cc~/K~/0f7c78~/a81f2b~ W~K K~' +
  ',K~/K~/K~/27315f~/27315f~/27315f~ ff7eb0/2fa8ff/ffd84d/ff7eb0/2fa8ff/ffd84d ff9a2e/8b6bf0/ff7a1a/ff9a2e/8b6bf0/ff7a1a ffd84d/ff7eb0/e5383b/ffd84d/ff7eb0/e5383b W' +
  ',K~ F/I I I/F' +
  ',=5f7fa82f82967a86c86f7b8c3b6fb0d95f7c2f9a808d66c9e08a42 =ffd84dffc2dcffe9a8ff9aa2a6f0dcc4e6ffffe0b8c9f7a8c4e6ff K W' +
  ',=3fa34aff8a4c8a5be01f9a8ae0457b3f7fe0c9a227b05fc9 =ffe9a8c4e6ffffe9a81c1f55c4f0d61c1f55ffd3e0d8f5a0 =c4202a7a2fd0ff4f7effd84d4a3ae0ffd84d1f7d5c1f6f78 K' +
  ',=bcc7e8ffa3cbb9a5ffa8714c82cdf57259eef0816f74c79f =1f7a6a5a22b04a2fc41f5f6e1f4fb8c4f0d6234a6e1f4a45 =ff7eb0d91e6bd6337fffd9c4ffffffff9ad5fff0eaf2fff5' +
  ',=a06a45bcc7e8c9783a7d61527fb4ffff8fc89a8bd87dbd784a9f98e0704a =ffd84d2f6fd0c4f0d6ffb98affe9a84a2fc4ffe0a81f4a45ffd3e0c4f0d6 =ffcfa0f0609affe6c4e8c4a8ffffffffe3f1e9e2fff0ffe8d8fff6ffe3d0 K' +
  ',=5a6178ff9a3dbcc7e88c96a8dca06c8a5be0ff92bd5fae9b =ffd3ea1f6f584a2fc4ffd84d0f6a72ffe9a827408bffd3e0 =ff86a8ffe3e3f0609affc4d4ffe3e3ff86a8d6336cffd9e2 =a9b2c88f3208e0701a4c566c5a2f0e4a22a0b02a621f6256' +
  ',=f2742bf2742bd9482b6f9be0e0508a7a80d0c97a2eb0563a4f9a8fa066d0 =1f5b551c1f5516324f4a1f6e1f4a6e6a1f4a4a2fa00f3a444a1f3e1f3f3a ffeccb K' +
  ',FW50 FW50/H/FW50/FW50/H/H H/FW50/FW50/H/FW50/H FW50/FW50/H/H/H/FW50';

/** The one that covers all but the eyes. */
export const NINJA = 2;

/** The dyes for hair. */
export const DYES = 'ff8a3dff5fa8ff6f611fa8c9a86bffe8a200f0485a2fb887ffc83dffd84dff8fc47fe3ffffb0a08fe8b0';

/** The places for dyed hair: a colour pair, and positions in DYES. The ranges of blocks with dyed hair are places in this list.
 * Ones in a row with the same hair and dyes are together: a character for the hair, like in COLOUR_RULES, one for each face,
 * like in HAIRS, and one digit in base 16 for each dye. */
export const DYED_PAIRS =
  '?D0135 ?F0145 ?EGH0134 ?IK0164 :DKH0135 :EIG0132 :F0162 QDKH0135 QEIG0132 QF0126 LDH0375 LEGB0374 LM0372 UDKH0325 UEIG0132 SDH0a25 HDH0a25 =DH0275 ?FJBM8 :EFGIc QNBEGb QJFM9 LGEFIa UBAMNd UFJL9 BFJBM9 KEGFHc KBANb HBACd MFIJM8';

/** Two pictures of cow spots: for each row, a bit for each column, with the highest for the left one. Three digits in base 16 for each row. */
export const COW_SPOTS = [
  'f00f1ce3c019c03800000',
  '1e01c6c0fe06460060000',
];

/** How hair is dyed, and how many patterns there are for each haircut. */
export const DYED = [45, 10, 2, 1, 4, 4, 4, 2, 2, 2, 1, 4];

/** What those are called, and then what the kinds of tape are called. */
export const DYED_NAMES = [
  'dyed stripe', 'dyed patch', 'dyed half', 'dyed tips',
  'slanted dye', 'grown-out roots', 'dyed roots', 'dyed middle',
  'checked hair', 'cow spots', 'dyed front locks', 'round spot',
  'two strips of tape', 'tape in three colours', 'taped lock', 'little bits of tape',
];

/** Tape on the left side of the hair, like PICTURES. */
export const TAPES = '/.5555//.6666 /.555/.666/.777 //555//666 /.55....77//....66...88';

/** The four colours that tape can have. A rule for each, like COLOUR_RULES. */
export const TAPE_RULES =
  'ff6fa8!ffc93c15789>DEGJNP!f0453aVWXYZ[\\]`!5b2bb00^_a!bdebff@!c9f7dc4/ffc93c!35b7f15789GJ!4fd08a>NP!ffc2dc1DE!5b2bb04VWXYZ[\\]`!1c3f9e0^_a!c9f7dc@/35b7f1!4fd08a5789GJ!ffc2dc>NP!bdebff1DE!1c3f9e4VWXYZ[\\]`!0f5a3c0^_a!5b2bb0@/4fd08a!ffc2dc5789GJ!bdebff>NP!c9f7dc1DE!0f5a3c4VWXYZ[\\]`!8a12300^_a!1c3f9e@';

/** Tears, stickers and mufflers. In each are, with an & between them: the name;
 * one digit each in base 16 for the eyes part, the column, if it follows the eyes, one more than the row, the lowest
 * and the highest row and if it needs a head with only hair, and then the sides; the picture, like PICTURES; the looks, like LOOKS; and the rules for the colours, like COLOUR_RULES. SPEC.md says what these are. */
export const MARKS = [
  'crying a river&4111900012&55/65/55/56/55/65/55/56&0001234 010134 020134 1001234 110134 120134 2001234 210134 220134 3001234 310134&2a96fa~a9dcff a9dcff~W',
  'laughing tears&4000800012&5/65/55&0001234 010134 020134 3001234 310134 600134 00056 01056 30056 31056 02056 60056&2a96fa~a9dcff a9dcff~W',
  'trickle&412190012&5/6/5/5/6/5/5/6&0001234 010134 020134 1001234 110134 2001234 210134 3001234 310134&2a96fa~a9dcff a9dcff~W',
  'big tear&402180012&.5/55/65&0001234 010134 020134 2001234 210134&2a96fa~a9dcff a9dcff~W',
  'sweat drop&41010012&.5/555/556&0001234 00101234 010134 0110134 020134 0210134 1001234 10101234 110134 1110134 120134 1210134 2001234 20101234 210134 2110134 220134 2210134 3001234 30101234 310134 3110134&2a96fa!a9dcff145789>@DEGJNP!1b6fe00^_a a9dcff!ffffff145789>@DEGJNP',
  'flower sticker&510290012&.5/565/.5&0001234 010134 020134 1001234 110134 120134 2001234 210134 220134 3001234 310134 600134&f0408a~/7a4de0~/2f7bff~ ffd84d/ffd84d/W',
  'heart sticker&510290012&5.5/555/.5&0001234 010134 020134 1001234 110134 120134 2001234 210134 220134 3001234 310134 600134&e5383b~/f0408a~/7a4de0~',
  'face paint&5112a000&55&1001234 2001234 3001234&d81b1b~/1f5fe0~/14803c~',
  'knitted muffler&6003a901&555655565556/556555655565/565556555655&0001 00101 0101 01101 0201 02101 2001 20101 2101 21101 2201 22101&e23b3b!a82432178>@DENP!6b0f1e59GJVWXZ\\!ff8a7aY[/2c6be0!1c489e15789<>BDEFGIJNPR!13265eTVWXYZ\\!5aa9ff[/1f8a5b!14603f15789>@DENP!0a3a26GJVWXZ\\!4fd08aY[/7a45d6!54289e25789<>BFGIJNPRTWZ!33135fVXY\\!a27bf0[^/ee5a8a!b7346214:=?@ACDEKLMOQU!701a3c<BFGWXZ\\!ff8fbdVY a82432!6b0f1e178>@DENP!e23b3bY[/1c489e!13265e15789<>BDEFGIJNPR!2c6be0[/14603f!0a3a2615789>@DENP!1f8a5bY[/54289e!33135f25789<>BFGIJNPRTWZ!7a45d6[^/b73462!701a3c14:=?@ACDEKLMOQU!ee5a8aVY',
  'knitted muffler&6003a911&555655565556/556555655565/565556555655&1001 10101 1101 11101 1201 12101 3001 30101 3101 31101 6001 6011 4101 4111 4201 4211 5101 5111 5201 5211&e23b3b!a82432178>@DENP!6b0f1e59GJVWXZ\\!ff8a7aY[/2c6be0!1c489e15789<>BDEFGIJNPR!13265eTVWXYZ\\!5aa9ff[/1f8a5b!14603f15789>@DENP!0a3a26GJVWXZ\\!4fd08aY[/7a45d6!54289e25789<>BFGIJNPRTWZ!33135fVXY\\!a27bf0[^/ee5a8a!b7346214:=?@ACDEKLMOQU!701a3c<BFGWXZ\\!ff8fbdVY a82432!6b0f1e178>@DENP!e23b3bY[/1c489e!13265e15789<>BDEFGIJNPR!2c6be0[/14603f!0a3a2615789>@DENP!1f8a5bY[/54289e!33135f25789<>BFGIJNPRTWZ!7a45d6[^/b73462!701a3c14:=?@ACDEKLMOQU!ee5a8aVY',
  'knitted muffler&6004a911&555655565556/556555655565/565556555655&000234 001234 01034 01134 02034 02134 200234 201234 21034 21134 22034 22134&e23b3b!a82432178>@DENP!6b0f1e59GJVWXZ\\!ff8a7aY[/2c6be0!1c489e15789<>BDEFGIJNPR!13265eTVWXYZ\\!5aa9ff[/1f8a5b!14603f15789>@DENP!0a3a26GJVWXZ\\!4fd08aY[/7a45d6!54289e25789<>BFGIJNPRTWZ!33135fVXY\\!a27bf0[^/ee5a8a!b7346214:=?@ACDEKLMOQU!701a3c<BFGWXZ\\!ff8fbdVY a82432!6b0f1e178>@DENP!e23b3bY[/1c489e!13265e15789<>BDEFGIJNPR!2c6be0[/14603f!0a3a2615789>@DENP!1f8a5bY[/54289e!33135f25789<>BFGIJNPRTWZ!7a45d6[^/b73462!701a3c14:=?@ACDEKLMOQU!ee5a8aVY',
  'muffler up to the nose&70029801&555555555555/555555555555/666666666666/555555555555&0000 0100 0200 2000 2100 2200&e23b3b!a82432178>@DENP!6b0f1e59GJVWXZ\\!ff8a7aY[/2c6be0!1c489e15789<>BDEFGIJNPR!13265eTVWXYZ\\!5aa9ff[/1f8a5b!14603f15789>@DENP!0a3a26GJVWXZ\\!4fd08aY[/7a45d6!54289e25789<>BFGIJNPRTWZ!33135fVXY\\!a27bf0[^/ee5a8a!b7346214:=?@ACDEKLMOQU!701a3c<BFGWXZ\\!ff8fbdVY a82432!6b0f1e178>@DENP!e23b3bY[/1c489e!13265e15789<>BDEFGIJNPR!2c6be0[/14603f!0a3a2615789>@DENP!1f8a5bY[/54289e!33135f25789<>BFGIJNPRTWZ!7a45d6[^/b73462!701a3c14:=?@ACDEKLMOQU!ee5a8aVY',
  'muffler up to the nose&70029811&555555555555/555555555555/666666666666/555555555555&1000 1100 1200 3000 3100 4100 4200 5100 5200 6000&e23b3b!a82432178>@DENP!6b0f1e59GJVWXZ\\!ff8a7aY[/2c6be0!1c489e15789<>BDEFGIJNPR!13265eTVWXYZ\\!5aa9ff[/1f8a5b!14603f15789>@DENP!0a3a26GJVWXZ\\!4fd08aY[/7a45d6!54289e25789<>BFGIJNPRTWZ!33135fVXY\\!a27bf0[^/ee5a8a!b7346214:=?@ACDEKLMOQU!701a3c<BFGWXZ\\!ff8fbdVY a82432!6b0f1e178>@DENP!e23b3bY[/1c489e!13265e15789<>BDEFGIJNPR!2c6be0[/14603f!0a3a2615789>@DENP!1f8a5bY[/54289e!33135f25789<>BFGIJNPRTWZ!7a45d6[^/b73462!701a3c14:=?@ACDEKLMOQU!ee5a8aVY',
  'muffler with a hanging end&800298012&555555555555/666666655566/555555655565/555555677765&0000 0100 0200 2000 2100 2200&e23b3b!a82432178>@DENP!6b0f1e59GJVWXZ\\!ff8a7aY[/2c6be0!1c489e15789<>BDEFGIJNPR!13265eTVWXYZ\\!5aa9ff[/1f8a5b!14603f15789>@DENP!0a3a26GJVWXZ\\!4fd08aY[/7a45d6!54289e25789<>BFGIJNPRTWZ!33135fVXY\\!a27bf0[^/ee5a8a!b7346214:=?@ACDEKLMOQU!701a3c<BFGWXZ\\!ff8fbdVY a82432!6b0f1e178>@DENP!e23b3bY[/1c489e!13265e15789<>BDEFGIJNPR!2c6be0[/14603f!0a3a2615789>@DENP!1f8a5bY[/54289e!33135f25789<>BFGIJNPRTWZ!7a45d6[^/b73462!701a3c14:=?@ACDEKLMOQU!ee5a8aVY ffe9d6/ffd23f/f5f0dc/ffb3d0/fff0f4',
  'muffler with a hanging end&800298112&555555555555/666666655566/555555655565/555555677765&1000 1100 1200 3000 3100 4100 4200 5100 5200 6000&e23b3b!a82432178>@DENP!6b0f1e59GJVWXZ\\!ff8a7aY[/2c6be0!1c489e15789<>BDEFGIJNPR!13265eTVWXYZ\\!5aa9ff[/1f8a5b!14603f15789>@DENP!0a3a26GJVWXZ\\!4fd08aY[/7a45d6!54289e25789<>BFGIJNPRTWZ!33135fVXY\\!a27bf0[^/ee5a8a!b7346214:=?@ACDEKLMOQU!701a3c<BFGWXZ\\!ff8fbdVY a82432!6b0f1e178>@DENP!e23b3bY[/1c489e!13265e15789<>BDEFGIJNPR!2c6be0[/14603f!0a3a2615789>@DENP!1f8a5bY[/54289e!33135f25789<>BFGIJNPRTWZ!7a45d6[^/b73462!701a3c14:=?@ACDEKLMOQU!ee5a8aVY ffe9d6/ffd23f/f5f0dc/ffb3d0/fff0f4',
];

/** How many sets of designs there are. */
export const NEWEST_SET = 1;

/** The set for a call that does not ask for one. It stays the same until a new major version. */
export const DEFAULT_SET = 1;

/** How many different Peeks there are. */
export const PEEK_COUNT = 954258504;

/** For each set, how many of 10,000 texts, and of 10,000 ids that count up, get each kind. */
export const CHANCES = [
  [4533, 70, 75, 60, 300, 890, 60, 350, 540, 60, 60, 60, 350, 600, 100, 100, 35, 60, 40, 60, 35, 40, 30, 50, 160, 60, 40, 67, 67, 67, 67, 66, 66, 250, 100, 2, 40, 90, 60, 40, 80, 20, 50, 9, 15, 5, 10, 11],
];

/** A block is one drawing in a range of colour pairs. They are in the order of their numbers.
 * Ones in a row that differ only in what they wear are a group. One digit per group for its pose, wear, head and eyes. */
export const BLOCK_PARTS = [
  '0000000000000000000000000000000000112200000000000000000000112211220000000000000000000000000001211221111222200000000000012012000000000000000000000000112211112222001201233333333333000000000012',
  '0000000000001100110000000000000000000000000000000000000000111111111100000033333333333322222222222222222222200001100000000111122000000000000000000044444433333333011122200001122222000000222222',
  '0000222222110022013333332222220011111101222222222222222201000001010033333300000000000000001100000000011001100110033333311000000333333222222222222200000000000000000000000110000001222222000000',
  '0011010101010101000001110101016767010133010101010101010188010100006766677701010101010101000011101010000000045454544455533333867333888333366677788801010100110011222222201010101100444555345833',
];

/** What the blocks of each group wear, one character each, counting from the character 0 for -24. So G is nothing, F a cat mouth,
 * E and the ones before it are in DYED, and the four before those are the kinds of tape. */
export const BLOCK_THINGS =
  'G F G F A A @ @ > > G G KLMNOPQR`a KLMNOPQR`a = = fgh fgh 98 7 6 98 7 6 < < ; ; : : G G G G G G G G G G E E A A D D ? ? C C ? ? B B > > G G KLMNOPQR`a KLMNOPQR`a KLMNOPQR`a KLMNOPQR`a fgh fgh fgh fgh KLMNOPQR`a KLMNOPQR`a 98 7 6 98 7 6 k k l l m m n n o o p p STUVWXYZ[\\]^_bcde STUVWXYZ[\\]^_bcde HIi j HIi j J J J STUVWXYZ[\\]^_bcde STUVWXYZ[\\]^_bcde STUVWXYZ[\\]^_bcde STUVWXYZ[\\]^_bcde HIi j HIi j HIi j HIi j G G G G KLMNOPQR`a KLMNOPQR`a 98 7 6 98 7 6 G G KLMNOPQR`a KLMNOPQR`a KLMNOPQR`a KLMNOPQR`a STUVWXYZ[\\]^_bcde STUVWXYZ[\\]^_bcde 98 7 6 98 7 6 E D C B D C B D C B D C B q q q q q q klmno p klmno p klmno p klmno p G KLMNOPQR`a KLMNOPQR`a KLMNOPQR`a STUVWXYZ[\\]^_bcde STUVWXYZ[\\]^_bcde STUVWXYZ[\\]^_bcde G G G G KLMNOPQR`a KLMNOPQR`a STUVWXYZ[\\]^_bcde STUVWXYZ[\\]^_bcde J H H D C B D C B STUVWXYZ[\\]^_bcde STUVWXYZ[\\]^_bcde STUVWXYZ[\\]^_bcde STUVWXYZ[\\]^_bcde STUVWXYZ[\\]^_bcde STUVWXYZ[\\]^_bcde';

/** Which kind each group is. All faces of a kind are equally likely. One character per group, counting from the character 0. */
export const BLOCK_KINDS =
  '00001122334455667788888899::;;<<<<====>>??@@AABBCCDDEEFFGGHHHHHHHHIIJJJJJJKKLLMMNNOOPPQQRRRRSSSTTTTTTTTTTTTUUUUVVVVVVVVWWWWWWWWWWWWWWWWWWWWWWWWWWWXXYYYYZZZZZZZZ[[[[[[[\\\\\\\\]]]]]]]^^^^^^______';

/** The number of faces of each block in a group, for each variant of what it wears, and before POSE_TIMES. */
export const BLOCK_FACES = [
  68796, 15072, 18144, 5024, 28912, 8320, 28912, 8320, 14456, 4160, 5838, 1680, 8896, 2560, 14456, 4160, 2826, 126, 71168, 17792,
  71168, 20480, 5120, 20480, 14456, 4160, 7228, 2080, 28912, 8320, 22365, 5040, 2520, 840, 5838, 1680, 5838, 1680, 1256, 168,
  325260, 93600, 7228, 2080, 72280, 20800, 28912, 8320, 14456, 4160, 7228, 2080, 7228, 2080, 3614, 1040, 10080, 1680, 1807, 520,
  1807, 520, 2826, 126, 2826, 126, 1170, 390, 9360, 2160, 9360, 3120, 720, 3120, 2064, 640, 2064, 640, 2064, 640,
  2064, 640, 2064, 640, 516, 160, 1807, 520, 2826, 5652, 126, 252, 4, 4, 4, 556, 160, 556, 160, 2826,
  5652, 126, 252, 2826, 5652, 126, 252, 5044, 6708, 8484, 14448, 1212, 2064, 9696, 2424, 9696, 16512, 4128, 16512, 168,
  168, 52, 16, 16, 780, 360, 120, 416, 96, 416, 6240, 1440, 6240, 2880, 640, 128, 64, 184600, 36920, 18460,
  41600, 8320, 4160, 25600, 5120, 2560, 129, 40, 129, 40, 129, 40, 2064, 516, 640, 160, 2064, 516, 640, 160,
  466, 4, 4, 4, 4, 4, 4, 108, 72, 252, 168, 308, 160, 308, 160, 4, 27, 63, 62080, 12416,
  6208, 82560, 16512, 8256, 16, 1212, 2064, 240, 16, 16,
];

/** How many times as many faces each pose has: turned to two sides, or from two sides with a hand or without. */
export const POSE_TIMES = [1, 2, 1, 4];

/** How many groups in a row have this set, this first pair, this many pairs, and this many that can be given by name. */
export const BLOCK_RUNS = [
  [4, 1, 0, 392, 380],
  [6, 1, 0, 39, 39],
  [4, 1, 0, 392, 380],
  [2, 1, 0, 37, 37],
  [8, 1, 0, 392, 380],
  [6, 1, 0, 37, 37],
  [10, 1, 0, 392, 380],
  [2, 1, 0, 39, 39],
  [2, 1, 39, 44, 44],
  [6, 1, 0, 39, 39],
  [2, 1, 39, 44, 44],
  [2, 1, 0, 39, 39],
  [2, 1, 39, 44, 44],
  [18, 1, 0, 392, 380],
  [12, 1, 0, 380, 380],
  [47, 1, 0, 392, 380],
  [13, 1, 0, 39, 39],
  [14, 1, 0, 380, 380],
  [18, 1, 0, 392, 380],
  [6, 1, 0, 39, 39],
  [6, 1, 0, 392, 380],
] as const;

/** The stars of each pose, wear, head and eyes. */
export const STARS = [[0, 1, 1, 5], [0, 1, 3, 2, 3], [0, 0, 2, 1], [0, 0, 5, 2, 3, 3, 1, 1, 2]];

/** One choice for a part of a Peek. */
export interface Part {
  /** For people to read. It may be renamed, so compare positions in the lists, not names. */
  readonly name: string;
  /** Chances out of 1,000 that a text gets it, in the default set. It is 0 for what only later sets have. */
  readonly chance: number;
  /** What it adds to the stars of a Peek. */
  readonly stars: number;
}
/** Which way a Peek looks in. */
export const POSES: readonly Part[] = [
  { name: 'Front', chance: 910.3011, stars: 0 },
  { name: 'Turned', chance: 58.4659, stars: 1 },
  { name: 'Hanging', chance: 29.233, stars: 1 },
  { name: 'Stepping in', chance: 2, stars: 5 },
];

/** How special the thing is that a Peek wears. */
export const WEAR: readonly Part[] = [
  { name: 'Nothing', chance: 752.9021, stars: 0 },
  { name: 'Something small', chance: 150.4068, stars: 1 },
  { name: 'Something special', chance: 41.691, stars: 3 },
  { name: 'An animal hood', chance: 45, stars: 2 },
  { name: 'A ghost', chance: 10, stars: 3 },
];

/** The kinds of head. */
export const HEADS: readonly Part[] = [
  { name: 'Plain hair', chance: 746.1265, stars: 0 },
  { name: 'Ears or a tuft', chance: 105.0768, stars: 0 },
  { name: 'Dyed hair', chance: 86.9065, stars: 2 },
  { name: 'Tape in the hair', chance: 61.8902, stars: 1 },
];

/** The kinds of eyes, and what is around them. */
export const EYES: readonly Part[] = [
  { name: 'Both open', chance: 727.0723, stars: 0 },
  { name: 'Wink or twitch', chance: 190.9277, stars: 0 },
  { name: 'Boom', chance: 0.9, stars: 5 },
  { name: 'UwU', chance: 10.2196, stars: 2 },
  { name: 'Tears', chance: 6.5317, stars: 3 },
  { name: 'Cheek sticker', chance: 10.4749, stars: 3 },
  { name: 'Knitted muffler', chance: 37.3816, stars: 1 },
  { name: 'Muffler up to the nose', chance: 9.603, stars: 1 },
  { name: 'Muffler with a hanging end', chance: 6.8893, stars: 2 },
];

/** How rare a Peek is. */
export interface Rank {
  /** For people to read. It may be renamed, so compare positions in `RANKS`, not names. */
  readonly name: string;
  /** Chances out of 1,000 that a text gets this rank, in the default set. */
  readonly chance: number;
  /** How many Peeks of this rank the default set can give out: every face in every light colour pair. */
  readonly room: number;
}
/** The ranks, from the most common to the rarest. */
export const RANKS: readonly Rank[] = [
  { name: 'Common', chance: 483.3, room: 43530520 },
  { name: 'Uncommon', chance: 273, room: 266823460 },
  { name: 'Rare', chance: 165.5, room: 217129868 },
  { name: 'Epic', chance: 73.2, room: 297687208 },
  { name: 'Mythic', chance: 5, room: 104110888 },
];

/** A walk goes over all Peeks of one set, kind and range of colours. Every step changes the face and the hair.
 * The numbers are: set, kind, firstPair, pairs, pairStep, faceStep. */
export const WALKS = [
  [1, 0, 0, 380, 179, 66153],
  [1, 1, 0, 39, 16, 23011],
  [1, 2, 0, 39, 16, 23011],
  [1, 3, 0, 39, 16, 11507],
  [1, 4, 0, 380, 179, 4649],
  [1, 5, 0, 380, 179, 184085],
  [1, 6, 0, 37, 15, 11507],
  [1, 7, 0, 380, 179, 32843],
  [1, 8, 0, 380, 179, 184085],
  [1, 9, 0, 37, 15, 11507],
  [1, 10, 0, 37, 15, 5753],
  [1, 11, 0, 37, 15, 23011],
  [1, 12, 0, 380, 179, 19016],
  [1, 13, 0, 380, 179, 13939],
  [1, 14, 0, 380, 179, 881],
  [1, 15, 0, 39, 16, 258871],
  [1, 16, 39, 44, 9, 5753],
  [1, 17, 0, 39, 16, 57527],
  [1, 18, 0, 39, 16, 23011],
  [1, 19, 0, 39, 16, 11507],
  [1, 20, 39, 44, 9, 5753],
  [1, 21, 0, 39, 16, 5753],
  [1, 22, 39, 44, 9, 2877],
  [1, 23, 0, 380, 179, 7271],
  [1, 24, 0, 380, 179, 210697],
  [1, 25, 0, 380, 179, 25067],
  [1, 26, 0, 380, 179, 24919],
  [1, 27, 0, 380, 179, 6685],
  [1, 28, 0, 380, 179, 6685],
  [1, 29, 0, 380, 179, 6685],
  [1, 30, 0, 380, 179, 6685],
  [1, 31, 0, 380, 179, 6685],
  [1, 32, 0, 380, 179, 1671],
  [1, 33, 0, 380, 179, 53212],
  [1, 34, 0, 380, 179, 21893],
  [1, 35, 0, 380, 179, 31],
  [1, 36, 0, 380, 179, 114799],
  [1, 37, 0, 380, 179, 21439],
  [1, 38, 0, 380, 179, 105283],
  [1, 39, 0, 380, 179, 38719],
  [1, 39, 0, 39, 16, 204601],
  [1, 40, 0, 380, 179, 629],
  [1, 41, 0, 380, 179, 1883],
  [1, 42, 0, 380, 179, 105283],
  [1, 43, 0, 380, 179, 911],
  [1, 44, 0, 380, 179, 1483],
  [1, 45, 0, 380, 179, 73141],
  [1, 46, 0, 39, 16, 116211],
  [1, 47, 0, 380, 179, 81867],
] as const;
