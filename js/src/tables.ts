// Written by design/settle.mjs. Do not change it by hand.

/** The starting number. It goes in front of every text before hashing. */
export const SALT = 'v700160:';

/** Every colour of a face, six digits each. The first ones go with warm cheeks. */
export const FACES =
  'ffdac6ffd3e0ffc9a3fff3e4ffe9a8c4f0d6c3ddffe6f4b4a8e6c4bdefeaded3ff2f62d6db3f6e1f7d5c6c44ccc9522f7e48280f7c78212c4f4c2f702b2f3a';

/** How many of those that are. */
export const WARM_FACES = 3;

/** Every hair colour with its faces: one character each, counting from the character A. A dash is for dark faces. */
export const HAIRS =
  'ff8468DEe5492fDAEBc9522fDAECF7e4828DAECB5e3524ACEFGd98a00DE55751cDHEA1f5b49IDEAH1f7d5cFDHEB0f7c78JDEAF2f62d6GDEAK3f6fe8DGEB212c4fGAEBK2c4a7cGCDF6c44ccKDEBF4c2f70KBCAJdb3f6eBDEAG2b2f3aFKDJCf0588eDBE8c2f4bBDAEa63d9bBKDE3b3fa8KGBE1b8fa8JDEB3e8e41HDEA5a6472GDFBb8336aADKJ14505cICEJc3ddff-Lffd3e0-Mc4f0d6-Nded3ff-Offdac6-Pffe9a8-Qbdefea-Rffd25e-Sffa6c9-Tff8468-Sffcb47-Ucdbbff-U';

/** The colours of small things, six digits each. */
export const ACCENTS = 'e5492f2f62d62fb887f0588e8b6bf0ff9a2e';

/** The row where the face starts, for each column. These are for a Peek that wears nothing.
 * Each also comes one row higher and one row lower, if there is room and it is not here already. */
export const HAIRCUT_SHAPES =
  '665555555566666554455666666655544445544445556666655444444556666543345666' +
  '665544556655566556655665444456654444345555555543444455556666666655554444' +
  '444444666666666666444444555543345555444555566677777666555444656565656565' +
  '766655556667555667766555776655555555555555556677544566665445665566556655' +
  '655566665556433344555666666555443334554444444455765544445567666777777666' +
  '665544445566544455554445665555665555444566665444655544445556566655556665' +
  '455566665554664444446666555444555666665566665566776544445677544566654455' +
  '666544566654456665566654667755557766556677665544';

/** The same for the haircuts that came later. The eyes keep one more column away from these.
 * Each also comes mirrored, and then at those heights. */
export const MORE_HAIRCUT_SHAPES =
  '334455667777333555557777444444446777456745674567465746475656573657365736' +
  '664466446644447744447744566775566775456654456654888885588888663366666666' +
  '444774444444333333456764666636663666777765433333';

/** How many of the first ones, from the start, are also for heads that can wear glasses. */
export const PLAIN_HEADS = 15;

/** The same for heads with ears or a tuft, with glasses or without. */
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

/** Under an accessory. */
export const CUTS =
  '766555555667666665555555555555566666555566665555566556655665665566665566';

/** Eyes, gap, cheeks and mouth, for each choice of eyes.
 * Ones that differ only in the mouth are together: the digits after the third are all mouths. */
export const LOOKS = [
  '0001234 00101234 010134 0110134 020134 0210134 1001234 10101234 110134 1110134 120134 1210134 2001234 20101234 210134 2110134 220134 2210134 3001234 30101234 310134 3110134 600134 601134 00056 00156 01056 01156 10056 10156 11056 11156 20056 20156 21056 21156 30056 30156 31056 31156 60056 60156',
  '410134 411134 420134 421134 510134 511134 520134 521134',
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
  'classic shades', 'aviators', 'round glasses', 'ski goggles', 'patch',
];

/** One character for each of them: how many variants it has. */
export const VARIANTS =
  '11333333313331213123331131331366662';

/** One digit for each: if it goes over the eyes. 1 is glasses with a crooked smile below, 2 other glasses, 3 an eye patch. */
export const OVER =
  '11000000000000000000000000000022223';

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
  ' ///55/..55/....55.....5/..6...55555/..78..55555/.......555';

/** For each, the rules that give its colours, with a comma between them. See colours.ts. */
export const COLOUR_RULES =
  'K W 8da2c8' +
  ',W ff3b3b 2fa8ff' +
  ',HK72 A' +
  ',A AK35' +
  ',A |ffc83dffc83dffc83dffc83dffc83dffffff' +
  ',G!7bd88f0125@BKLMNOPQRSTUV/ff9ec0!ffc83d@BKLMNOPQSV/W!ff9ec0KLMNQV e09a12!3e9e5c0125@BKLMNOPQRSTUV/d65a8a!e09a12@BKLMNOPQSV/c9d2e3!d65a8aKLMNQV' +
  ',W A AK28' +
  ',AW45 A' +
  ',+RU G ff7eb0/3f8cff/2fb887 W' +
  ',+RU G K ff9a2e e09a12' +
  ',+RU/+LOPS/+KNV G/ff9ec0/7fd3ff' +
  ',G A e09a12' +
  ',+367:=>CDEHIJ/+47<=?ACEJ/+347=>?CEHJ 5b3fd6/27315f/8e2f5c G W' +
  ',G' +
  ',f2542d/2f7bff ff9a2e/7fd3ff ffd84d/W' +
  ',+G 6cc24a W K 3f8f34' +
  ',+G ff7eb0/W/8b6bf0 W/8b6bf0/ff7eb0 8b6bf0/ff7eb0/W G 6cc24a' +
  ',+12@I e5383b 8d97ab G 3f8cff' +
  ',+1234C/+47<=?ACGJ 9a5b2e/3a3340 6e3d1c/c9d2e3' +
  ',+47<A K e5383b/3f8cff/G' +
  ',+MSV/+12@I/+:; a9b4c6/e5383b/2f7bff 4a5368/K/K e6ecf5/ff9c94/a9ccff 6f7b91/a81f2b/1c4fb0' +
  ',+MSV/+12@I/+:; e6ecf5/ff9c94/a9ccff a9b4c6/e5383b/2f7bff 4a5368/K/K 6f7b91/a81f2b/1c4fb0' +
  ',+0125@T d9703f f4a070 a84e28' +
  ',+0125@T 6cc24a 3f8f34 a84e28 f4a070 d9703f' +
  ',+KLNOPQ W ff7eb0/2fb887/8b6bf0 ff7eb0/ffd84d/ff9a2e' +
  ',+KLNOPQ W ffe08a ffc21f' +
  ',+12@I/+:;/+47<A a81f2b/1c4fb0/0e0b15 e5383b/2f7bff/K W' +
  ',+12@I/+:;/+47<A W e5383b/2f7bff/K a81f2b/1c4fb0/0e0b15' +
  ',+015T ff7a1a W d95b05' +
  ',+0RTU/+3478<=?ACEGHJ/+KLMNOPQ d9731a/332e40/d8d2c4 ff9a3d/4a4458/f4f1ea K/ffd84d/K' +
  ',K~/6b3f22~/1c2f6b~/b3202c~/1f5b49~/4c2f70~ W~K' +
  ',6b3f22~/27315f~/1f5b49~/4c2f70~/2b2f3a~/a63a1e~ 432822~/1e2143~/1a3837~/32204c~/20202f~/64261f~ W~K' +
  ',2f62d6~/1f7d5c~/6c44cc~/K~/0f7c78~/a81f2b~ W~K K~' +
  ',K~/K~/K~/27315f~/27315f~/27315f~ ff7eb0/2fa8ff/ffd84d/ff7eb0/2fa8ff/ffd84d ff9a2e/8b6bf0/ff7a1a/ff9a2e/8b6bf0/ff7a1a ffd84d/ff7eb0/e5383b/ffd84d/ff7eb0/e5383b W' +
  ',K~ F/I I I/F';

/** The one that covers all but the eyes. */
export const NINJA = 2;

/** The dyes for hair. */
export const DYES = 'ffffff ffc83d ff7eb0 7fd3ff 7be0a8 b79bff e5383b 2f62d6 6c44cc';

/** The dyes of each colour pair, as positions in that list. There are four, and one more if the first is white. */
export const DYE_OF =
  '3478 03578 3578 03578 03578 04578 3578 03578 03578 03578 01578 2578 02578 02357 03578 02457 02567 05678 02357 02567 01267 3578 03578 2578 2578 02578 02578 02568 2568 02356 02568 2356 02568 2568 2568 02356 04568 01256 2356 02356 02356 02568 01256 2346 02356 02356 01246 2346 01246 02346 01246 01267 02567 02356 04567 01267 01256 02356 2356 01256 01246 2346 02356 02456 01256 01246 02456 02356 02356 01256 04578 3478 03578 03578 01578 02567 01678 2567 02567 05678 3478 01478 03478 02457 2357 02357 02357 01245 01245 1345 02345 01246 01256 02456 02356 01256 1246 02356 01246 2568 2568 02568 02568 01256 2345 01256 02456 03457 3457 01247 01257 02568 02356 02356 01256 1256 4578 2678 1246 2578 5678 2678 5678 04678 03478 5678 1678';

/** How hair is dyed, and how many patterns there are for each haircut. */
export const DYED = [45, 10, 2, 1];

/** What those are called, and then what the kinds of tape are called. */
export const DYED_NAMES = [
  'dyed stripe', 'dyed patch', 'dyed half', 'dyed tips',
  'two strips of tape', 'tape in three colours', 'taped lock', 'little bits of tape',
];

/** Tape on the left side of the hair, like PICTURES. */
export const TAPES = '/.5555//.6666 /.555/.666/.777 //555//666 /.55....77//....66...88';

/** The four colours that tape can have. A rule for each, like COLOUR_RULES. */
export const TAPE_RULES =
  'ff6fa8!ffc93c12689:;@DFGI!f0453aKLMNOPQRU!5b2bb00STV!bdebffB!c9f7dc5/ffc93c!35b7f1689:DI!ffc2dc1@FG!5b2bb05KLMNOPQRU!4fd08a2;!1c3f9e0STV!c9f7dcB/35b7f1!4fd08a689:DI!bdebff1@FG!1c3f9e5KLMNOPQRU!ffc2dc2;!0f5a3c0STV!5b2bb0B/4fd08a!ffc2dc689:DI!c9f7dc1@FG!0f5a3c5KLMNOPQRU!bdebff2;!8a12300STV!1c3f9eB';

/** Tears, stickers and mufflers. In each are, with an underscore between them: the name;
 * one digit each in base 16 for the eyes part, the column, if it follows the eyes, one more than the row, the lowest
 * and the highest row and if it needs a head with only hair, and then the sides; the picture, like PICTURES; the looks, like LOOKS; and the rules for the colours, like COLOUR_RULES. SPEC.md says what these are. */
export const MARKS = [
  'crying a river_4111900012_55/65/55/56/55/65/55/56_0001234 010134 020134 1001234 110134 120134 2001234 210134 220134 3001234 310134_2f9bff~a9dcff a9dcff~W',
  'laughing tears_4000800012_5/65/55_0001234 010134 020134 3001234 310134 600134 00056 01056 30056 31056 60056_2f9bff~a9dcff a9dcff~W',
  'trickle_412190012_5/6/5/5/6/5/5/6_0001234 010134 020134 1001234 110134 2001234 210134 3001234 310134_2f9bff~a9dcff a9dcff~W',
  'big tear_402180012_.5/55/65_0001234 010134 020134 2001234 210134_2f9bff~a9dcff a9dcff~W',
  'sweat drop_41010012_.5/555/556_0001234 00101234 010134 0110134 020134 0210134 1001234 10101234 110134 1110134 120134 1210134 2001234 20101234 210134 2110134 220134 2210134 3001234 30101234 310134 3110134_2f9bff!a9dcff125689:;@BFG!1b6fe00STV a9dcff!ffffff125689:;@BFG',
  'flower sticker_510290012_.5/565/.5_0001234 010134 020134 1001234 110134 120134 2001234 210134 220134 3001234 310134 600134_f0408a~/7a4de0~/2f7bff~ ffd84d/ffd84d/W',
  'heart sticker_510290012_5.5/555/.5_0001234 010134 020134 1001234 110134 120134 2001234 210134 220134 3001234 310134 600134_e5383b~/f0408a~/7a4de0~',
  'face paint_5112a000_55_1001234 2001234 3001234_d81b1b~/1f5fe0~/14803c~',
  'knitted muffler_6003a901_555655565556/556555655565/565556555655_0001 00101 0101 01101 0201 02101 2001 20101 2101 21101 2201 22101_e23b3b!a824321289;@BFG!6b0f1e6:DIKLMOQ!ff8a7aNP/1c489e!2c6be003457<=?ABCEJRSTUV!13265eKLMNOQ!5aa9ffP/1f8a5b!14603f12689:;@BDFG!0a3a26IKLMOQ!4fd08aNP/7a45d6!54289e2689:;>DHILO!33135f3KMNQ!a27bf0PS/ee5a8a!b7346215BFG!701a3c@LMOQ!ff8fbdKN a82432!6b0f1e1289;@BFG!e23b3bNP/1c489e!13265e12689:;>@DFGHI!2c6be0P/14603f!0a3a2612689:;@BDFG!1f8a5bNP/54289e!33135f2689:;>DHILO!7a45d6PS/b73462!701a3c15BFG!ee5a8aKN',
  'knitted muffler_6003a911_555655565556/556555655565/565556555655_1001 10101 1101 11101 1201 12101 3001 30101 3101 31101 6001 6011 4101 4111 4201 4211 5101 5111 5201 5211_e23b3b!a824321289;@BFG!6b0f1e6:DIKLMOQ!ff8a7aNP/1c489e!2c6be003457<=?ABCEJRSTUV!13265eKLMNOQ!5aa9ffP/1f8a5b!14603f12689:;@BDFG!0a3a26IKLMOQ!4fd08aNP/7a45d6!54289e2689:;>DHILO!33135f3KMNQ!a27bf0PS/ee5a8a!b7346215BFG!701a3c@LMOQ!ff8fbdKN a82432!6b0f1e1289;@BFG!e23b3bNP/1c489e!13265e12689:;>@DFGHI!2c6be0P/14603f!0a3a2612689:;@BDFG!1f8a5bNP/54289e!33135f2689:;>DHILO!7a45d6PS/b73462!701a3c15BFG!ee5a8aKN',
  'knitted muffler_6004a911_555655565556/556555655565/565556555655_000234 001234 01034 01134 02034 02134 200234 201234 21034 21134 22034 22134_e23b3b!a824321289;@BFG!6b0f1e6:DIKLMOQ!ff8a7aNP/1c489e!2c6be003457<=?ABCEJRSTUV!13265eKLMNOQ!5aa9ffP/1f8a5b!14603f12689:;@BDFG!0a3a26IKLMOQ!4fd08aNP/7a45d6!54289e2689:;>DHILO!33135f3KMNQ!a27bf0PS/ee5a8a!b7346215BFG!701a3c@LMOQ!ff8fbdKN a82432!6b0f1e1289;@BFG!e23b3bNP/1c489e!13265e12689:;>@DFGHI!2c6be0P/14603f!0a3a2612689:;@BDFG!1f8a5bNP/54289e!33135f2689:;>DHILO!7a45d6PS/b73462!701a3c15BFG!ee5a8aKN',
  'muffler up to the nose_70029801_555555555555/555555555555/666666666666/555555555555_0000 0100 0200 2000 2100 2200_e23b3b!a824321289;@BFG!6b0f1e6:DIKLMOQ!ff8a7aNP/1c489e!2c6be003457<=?ABCEJRSTUV!13265eKLMNOQ!5aa9ffP/1f8a5b!14603f12689:;@BDFG!0a3a26IKLMOQ!4fd08aNP/7a45d6!54289e2689:;>DHILO!33135f3KMNQ!a27bf0PS/ee5a8a!b7346215BFG!701a3c@LMOQ!ff8fbdKN a82432!6b0f1e1289;@BFG!e23b3bNP/1c489e!13265e12689:;>@DFGHI!2c6be0P/14603f!0a3a2612689:;@BDFG!1f8a5bNP/54289e!33135f2689:;>DHILO!7a45d6PS/b73462!701a3c15BFG!ee5a8aKN',
  'muffler up to the nose_70029811_555555555555/555555555555/666666666666/555555555555_1000 1100 1200 3000 3100 4100 4200 5100 5200 6000_e23b3b!a824321289;@BFG!6b0f1e6:DIKLMOQ!ff8a7aNP/1c489e!2c6be003457<=?ABCEJRSTUV!13265eKLMNOQ!5aa9ffP/1f8a5b!14603f12689:;@BDFG!0a3a26IKLMOQ!4fd08aNP/7a45d6!54289e2689:;>DHILO!33135f3KMNQ!a27bf0PS/ee5a8a!b7346215BFG!701a3c@LMOQ!ff8fbdKN a82432!6b0f1e1289;@BFG!e23b3bNP/1c489e!13265e12689:;>@DFGHI!2c6be0P/14603f!0a3a2612689:;@BDFG!1f8a5bNP/54289e!33135f2689:;>DHILO!7a45d6PS/b73462!701a3c15BFG!ee5a8aKN',
  'muffler with a hanging end_800298012_555555555555/666666655566/555555655565/555555677765_0000 0100 0200 2000 2100 2200_e23b3b!a824321289;@BFG!6b0f1e6:DIKLMOQ!ff8a7aNP/1c489e!2c6be003457<=?ABCEJRSTUV!13265eKLMNOQ!5aa9ffP/1f8a5b!14603f12689:;@BDFG!0a3a26IKLMOQ!4fd08aNP/7a45d6!54289e2689:;>DHILO!33135f3KMNQ!a27bf0PS/ee5a8a!b7346215BFG!701a3c@LMOQ!ff8fbdKN a82432!6b0f1e1289;@BFG!e23b3bNP/1c489e!13265e12689:;>@DFGHI!2c6be0P/14603f!0a3a2612689:;@BDFG!1f8a5bNP/54289e!33135f2689:;>DHILO!7a45d6PS/b73462!701a3c15BFG!ee5a8aKN ffe9d6/ffd23f/f5f0dc/ffb3d0/fff0f4',
  'muffler with a hanging end_800298112_555555555555/666666655566/555555655565/555555677765_1000 1100 1200 3000 3100 4100 4200 5100 5200 6000_e23b3b!a824321289;@BFG!6b0f1e6:DIKLMOQ!ff8a7aNP/1c489e!2c6be003457<=?ABCEJRSTUV!13265eKLMNOQ!5aa9ffP/1f8a5b!14603f12689:;@BDFG!0a3a26IKLMOQ!4fd08aNP/7a45d6!54289e2689:;>DHILO!33135f3KMNQ!a27bf0PS/ee5a8a!b7346215BFG!701a3c@LMOQ!ff8fbdKN a82432!6b0f1e1289;@BFG!e23b3bNP/1c489e!13265e12689:;>@DFGHI!2c6be0P/14603f!0a3a2612689:;@BDFG!1f8a5bNP/54289e!33135f2689:;>DHILO!7a45d6PS/b73462!701a3c15BFG!ee5a8aKN ffe9d6/ffd23f/f5f0dc/ffb3d0/fff0f4',
];

/** How many sets of designs there are. */
export const NEWEST_SET = 3;

/** The set for a call that does not ask for one. It stays the same until a new major version. */
export const DEFAULT_SET = 2;

/** How many different Peeks there are. */
export const PEEK_COUNT = 870125260;

/** For each set, the chances of every pose, wear, head and eyes, out of 1,000. */
export const CHANCES = [
  [[907, 45, 45, 3], [845, 120, 35], [840, 160], [879, 100, 1, 20]],
  [[907, 45, 45, 3], [845, 120, 35], [840, 120, 40], [879, 100, 1, 20]],
  [[908, 45, 45, 2], [850, 120, 30], [814, 120, 40, 26], [835, 100, 1, 20, 11, 11, 11, 8, 3]],
];

/** A block is one drawing in a range of colour pairs. They are in the order of their numbers.
 * Ones in a row that differ only in what they wear are a group. One digit per group for its pose, wear, head and eyes. */
export const BLOCK_PARTS = [
  '00000000000000000000000111111111111111111222222222222222222333333333333300000000000011111111111122222222222233330000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000',
  '00000000111122222222222000111122222222222000111122222222222000011222222212222212121212222212121212222212121212120000000000000000001222000000122200000012220000001222000000122200000000000000000000000000000000000',
  '00000111000000000000001111000000000000001111000000000000001001100000000100001100000000001100000000001100000000002222222222220122220000012222000001222200000122220000012222000000033333333333333333333333333333333',
  '00123013012300011122330013012300011122330013012300011122330010101000111000000011223300000011223300000011223300110000111133334444444444555555555566666666667777777777888888888800100001111333344445555666677778888',
];

/** What the blocks of each group wear, one character each, counting from the character 0. A slash is nothing, a dot is a
 * cat mouth, a dash is one of the later haircuts, a comma is that with a cat mouth, and + * ) ( are the four in DYED.
 * The four after those are the kinds of tape. */
export const BLOCK_THINGS =
  '/ . / / / / / / 3456789: 3456789: 3456789: 3456789: ;<=>?@ABCDE FG 01 ;<=>?@ABCDE FG 2 ;<=>?@ABCDE FG ;<=>?@ABCDE FG 01 / / / 3456789: 3456789: 3456789: 3456789: ;<=>?@ABCDE FG 01 ;<=>?@ABCDE FG 2 ;<=>?@ABCDE FG ;<=>?@ABCDE FG 01 / / / 3456789: 3456789: 3456789: 3456789: ;<=>?@ABCDE FG 01 ;<=>?@ABCDE FG 2 ;<=>?@ABCDE FG ;<=>?@ABCDE FG 01 / / / / 3456789: 3456789: ;<=>?@ABCDE FG 0 ;<=>?@ABCDE FG 2 0 HI JKLM NOPQ R NOPQ R HI JKLM HI JKLM HI JKLM HI JKLM NOPQ R NOPQ R HI JKLM HI JKLM HI JKLM HI JKLM NOPQ R NOPQ R HI JKLM HI JKLM HI JKLM HI JKLM HI JKLM + * ) ( + * ) ( + * ) ( / / + * ) ( 3456789:HI ;<=>?@ABCDE FG JKLM / / + * ) ( 3456789:HI ;<=>?@ABCDE FG JKLM / / + * ) ( 3456789:HI ;<=>?@ABCDE FG JKLM / / + * ) ( 3456789:HI ;<=>?@ABCDE FG JKLM / / + * ) ( 3456789:HI ;<=>?@ABCDE FG JKLM - , - \' & % $ \' & % $ \' & % $ \' & % $ \' & % $ \' & % $ \' & % $ \' & % $';

/** When blocks have the same parts, one with twice the weight comes up twice as often. One digit per group. */
export const BLOCK_WEIGHTS =
  '82888888222221221221212888222221221221212888222221221221212222222212212222222222222222222222222222222222222222226221622162212262212212226221221222622122122262212212226221221241434213421342134213421342134213421';

/** The number of faces of each block in a group, for each variant of what it wears, and before POSE_TIMES. */
export const BLOCK_FACES = [
  11193, 2988, 2952, 96, 332, 5334, 1008, 168, 762, 144, 6, 24, 762, 762, 135, 144, 144, 4, 6, 6,
  24, 24, 126, 5334, 1008, 168, 762, 144, 6, 24, 762, 762, 135, 144, 144, 4, 6, 6, 24, 24,
  126, 5334, 1008, 168, 762, 144, 6, 24, 762, 762, 135, 144, 144, 4, 6, 6, 24, 24, 126, 108,
  72, 252, 168, 390, 144, 390, 390, 27, 144, 144, 4, 63, 762, 762, 135, 270, 126, 252, 144, 144,
  6, 6, 24, 24, 762, 762, 135, 270, 126, 252, 144, 144, 6, 6, 24, 24, 762, 762, 135, 270,
  126, 252, 144, 144, 6, 6, 24, 24, 390, 390, 144, 144, 1783080, 396240, 79248, 39624, 336960, 74880, 14976, 7488,
  56160, 12480, 2496, 1248, 29796, 8316, 412560, 91680, 18336, 9168, 1782, 1782, 1782, 1782, 40248, 14448, 557280, 123840, 24768, 12384,
  3096, 3096, 3096, 3096, 16685, 2520, 383400, 85200, 17040, 8520, 540, 540, 540, 540, 3760, 840, 86400, 19200, 3840, 1920,
  180, 180, 180, 180, 7520, 1680, 172800, 38400, 7680, 3840, 360, 360, 360, 360, 5824, 1260, 1536, 29464, 46736, 18288,
  17272, 5568, 8832, 3456, 3264, 928, 1472, 576, 544, 68904, 109296, 42768, 40392, 119712, 189888, 74304, 70176, 20880, 33120, 12960,
  12240, 6960, 11040, 4320, 4080, 13920, 22080, 8640, 8160,
];

/** How many times as many faces each pose has: turned to two sides, or from two sides with a hand or without. */
export const POSE_TIMES = [1, 2, 1, 4];

/** How many groups in a row have this set, this first pair, this many pairs, and this many that can be given by name. */
export const BLOCK_RUNS = [
  [72, 1, 0, 127, 115],
  [52, 2, 0, 127, 115],
  [85, 3, 0, 127, 115],
] as const;

/** The stars of each pose, wear, head and eyes. */
export const STARS = [[0, 1, 1, 5], [0, 1, 3], [0, 1, 2, 1], [0, 1, 5, 2, 3, 3, 1, 1, 2]];

/** One choice for a part of a Peek. */
export interface Part {
  /** For people to read. It may be renamed, so compare positions in the lists, not names. */
  readonly name: string;
  /** Chances out of 1,000 that a text rolls it. A few combinations do not exist, and then one part gives way.
   * This is in the default set. It is 0 for what only later sets have. */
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
  { name: 'Ears or a tuft', chance: 120, stars: 1 },
  { name: 'Dyed hair', chance: 40, stars: 2 },
  { name: 'Tape in the hair', chance: 0, stars: 1 },
];

/** The kinds of eyes, and what is around them. */
export const EYES: readonly Part[] = [
  { name: 'Both open', chance: 879, stars: 0 },
  { name: 'Wink or twitch', chance: 100, stars: 1 },
  { name: 'Boom', chance: 1, stars: 5 },
  { name: 'UwU', chance: 20, stars: 2 },
  { name: 'Tears', chance: 0, stars: 3 },
  { name: 'Cheek sticker', chance: 0, stars: 3 },
  { name: 'Knitted muffler', chance: 0, stars: 1 },
  { name: 'Muffler up to the nose', chance: 0, stars: 1 },
  { name: 'Muffler with a hanging end', chance: 0, stars: 2 },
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
  { name: 'Common', chance: 565.8901794, room: 1630815 },
  { name: 'Uncommon', chance: 240.982644, room: 3231270 },
  { name: 'Rare', chance: 136.3211034, room: 273552110 },
  { name: 'Epic', chance: 51.7119284, room: 76153920 },
  { name: 'Mythic', chance: 5.0941448, room: 19538040 },
];

/** A walk goes over all Peeks of one set, rank and range of colours. Every step changes the face and the hair.
 * The numbers are: set, rank, firstPair, pairs, pairStep, faceStep. */
export const WALKS = [
  [1, 0, 0, 115, 96, 8764],
  [1, 1, 0, 115, 96, 15487],
  [1, 2, 0, 115, 96, 43759],
  [1, 3, 0, 115, 96, 63559],
  [1, 4, 0, 115, 96, 76511],
  [2, 1, 0, 115, 96, 1885],
  [2, 2, 0, 115, 96, 1426369],
  [2, 3, 0, 115, 96, 345709],
  [2, 4, 0, 115, 96, 28495],
  [3, 0, 0, 115, 96, 4379],
  [3, 1, 0, 115, 96, 82656],
  [3, 2, 0, 115, 96, 96611],
  [3, 3, 0, 115, 96, 1147885],
  [3, 4, 0, 115, 96, 892331],
] as const;

/** For each set, how many of every 10,000 ids that count up get each rank. */
export const QUOTAS = [
  [5659, 2680, 1124, 486, 51],
  [5659, 2410, 1363, 517, 51],
  [5246, 2599, 1434, 669, 52],
];
