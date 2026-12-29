// Written by design/settle.mjs. Do not change it by hand.

/** The starting number. It goes in front of every text before hashing. */
export const SALT = 'peeks 14374:';

/** Every colour of a face, six digits each. The first ones go with warm cheeks. */
export const FACES =
  'ffd8ccfec69dffd3e0fff06af0f6ffbdefeafff4e5ffe9a8c2daffc2edcbe6f4b499dbfef2bcffdcd3ff2f62d6db3f6e1f7d5c6c44ccc9522f7e48280f7c78212c4f4c2f702b2f3a';

/** How many of those that are. */
export const WARM_FACES = 3;

/** Every hair colour with its faces: one character each, counting from the character A. A dash is for dark faces. */
export const HAIRS =
  'e5492fDEFb3300cGABHDCEFI824b27DJFE5e3524GCFKDELd98a00E58751dDJEF1f5b49FDBE1f7d5cADFE0f7c78DEIK2f62d6DEFLCJ1e294dGBLDJFMEK1e497aHALFDENCK5a40ecAMEDIF4c3073MHGDIEJLKe52561EDFN2b2f3aHAILCKDMEf0588eE8a2b48BMENDFIa229abMEADIF3b3fa8GLMEDFAJK1b8fa8DEK3e8e41DEJ5a6472HLFNAEDKMb8336aHCMEDI14505cGALIDEKCc81e33GHACEDBIFN86101fGHABCEDIFNJM5a0f3cGHABCMNEDIFJL7d1a78GHACMNEDIFJd130aeGHCNEDAF691da7GHNMCEDIFAJL9b45e4GHNCEDF1c1a85GHNMILCEDFBAJK0a6a9cGHAILFEDJKCN054c1eGHABKJDEF2e6b30GHAKJDEB381046GHABNMCEDILFJKff8468GHe5492fGAHC824b27GAHBC5e3524ABHJId98a00GH58751dGKHA1f5b49JGHAK1f7d5cJGKHC0f7c78FGHAJ2f62d6IGHAN1e294dIAHCN1e497aIBGJ5a40ecNGHCJ4c3073NCBAFe52561CGHAI2b2f3aJNGFBf0588eGCH8a2b48CGAHa229abCNGH3b3fa8NICH1b8fa8FGHC3e8e41KGHA5a6472IGJCb8336aAGNF14505cJBHFc3ddff-Offd3e0-Pc4f0d6-Qded3ff-Rffdac6-Sffe9a8-Tbdefea-Uffd25e-Vffa6c9-Wff8468-Vffcb47-Xcdbbff-X';

/** The colours of small things, six digits each. */
export const ACCENTS = 'e5492f2f62d62fb887f0588e8b6bf0ff9a2e';

/** The row where the face starts, for each column of the left half. Any half goes with any mirrored one that ends within a row of it. */
export const HALVES =
  '666655777766665544433344544455555444334455345554456665544566554433567776' +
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
  ',G!7bd88f014>@BIMOUnopqrstuvwxy/ff9ec0!ffc83d@BMOnopqrstvy/W!ff9ec0nopqty e09a12!3e9e5c014>@BIMOUnopqrstuvwxy/d65a8a!e09a12@BMOnopqrstvy/c9d2e3!d65a8anopqty' +
  ',W A AK28' +
  ',AW45 A' +
  ',+ux G ff7eb0/3f8cff/2fb887 W' +
  ',+ux G K ff9a2e e09a12' +
  ',+ux/+orsv/+nqy G/ff9ec0/7fd3ff' +
  ',G A e09a12' +
  ',+12569;<ABCFGHILNQS/+36:;=?ACHJKLNPRT/+1236;<=ABCFHIJLNQRS 5b3fd6/27315f/8e2f5c G W' +
  ',G' +
  ',f2542d/2f7bff ff9a2e/7fd3ff ffd84d/W' +
  ',+E 6cc24a W K 3f8f34' +
  ',+E ff7eb0/W/8b6bf0 W/8b6bf0/ff7eb0 8b6bf0/ff7eb0/W G 6cc24a' +
  ',+01>GI e5383b 8d97ab G 3f8cff' +
  ',+01235A/+36:;=?AEHKST 9a5b2e/3a3340 6e3d1c/c9d2e3' +
  ',+36:?KPRT K e5383b/3f8cff/G' +
  ',+pvy/+01>GI/+9 a9b4c6/e5383b/2f7bff 4a5368/K/K e6ecf5/ff9c94/a9ccff 6f7b91/a81f2b/1c4fb0' +
  ',+pvy/+01>GI/+9 e6ecf5/ff9c94/a9ccff a9b4c6/e5383b/2f7bff 4a5368/K/K 6f7b91/a81f2b/1c4fb0' +
  ',+04Uw d9703f f4a070 a84e28' +
  ',+04Uw 6cc24a 3f8f34 a84e28 f4a070 d9703f' +
  ',+noqrst W ff7eb0/2fb887/8b6bf0 ff7eb0/ffd84d/ff9a2e' +
  ',+noqrst W ffe08a ffc21f' +
  ',+01>GI/+9/+36:?KPRT a81f2b/1c4fb0/0e0b15 e5383b/2f7bff/K W' +
  ',+01>GI/+9/+36:?KPRT W e5383b/2f7bff/K a81f2b/1c4fb0/0e0b15' +
  ',+04Uw ff7a1a W d95b05' +
  ',+Uuwx/+367:;=?ACEFHKST/+nopqrst d9731a/332e40/d8d2c4 ff9a3d/4a4458/f4f1ea K/ffd84d/K' +
  ',K~/6b3f22~/1c2f6b~/b3202c~/1f5b49~/4c2f70~ W~K' +
  ',6b3f22~/27315f~/1f5b49~/4c2f70~/2b2f3a~/a63a1e~ 432822~/1e2143~/1a3837~/32204c~/20202f~/64261f~ W~K' +
  ',2f62d6~/1f7d5c~/6c44cc~/K~/0f7c78~/a81f2b~ W~K K~' +
  ',K~/K~/K~/27315f~/27315f~/27315f~ ff7eb0/2fa8ff/ffd84d/ff7eb0/2fa8ff/ffd84d ff9a2e/8b6bf0/ff7a1a/ff9a2e/8b6bf0/ff7a1a ffd84d/ff7eb0/e5383b/ffd84d/ff7eb0/e5383b W' +
  ',K~ F/I I I/F';

/** The one that covers all but the eyes. */
export const NINJA = 2;

/** The dyes for hair. */
export const DYES = 'ffffff ffc83d ff7eb0 7fd3ff 7be0a8 b79bff e5383b 2f62d6 6c44cc';

/** The first of the colour pairs that everything comes in. */
export const FIRST_CLASSIC = 274;

/** The dyes of each of those pairs, as positions in that list. There are four, and one more if the first is white. */
export const DYE_OF =
  '3478 03578 3578 03578 03578 04578 2578 02578 02357 03578 02457 02567 05678 02357 02567 01267 3578 03578 2578 2578 02578 02578 2568 2568 02356 02568 2356 02568 2568 2568 02356 04568 01256 2356 02356 02356 02568 01256 2346 02356 02356 01246 01267 02567 02356 04567 01267 01256 02356 2356 01256 01246 2346 02356 02456 01256 01246 02456 02356 02356 01256 04578 3478 03578 03578 01578 02567 01678 2567 02567 05678 3478 01478 03478 02457 2357 02357 02357 01245 01245 1345 02345 01246 01256 02456 02356 01256 1246 02356 01246 2568 2568 02568 02568 01256 2345 01256 02456 03457 3457 01247 01257 1256 02356 02356 01256 1256 4578 2678 1246 2578 5678 2678 5678 04678 03478 5678 1678';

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
  'ff6fa8!ffc93c05789>DEGIMO!f0453anopqrstux!5b2bb0Uvwy!bdebff@!c9f7dc4/ffc93c!35b7f15789GI!4fd08a>MO!ffc2dc0DE!5b2bb04nopqrstux!1c3f9eUvwy!c9f7dc@/35b7f1!4fd08a5789GI!ffc2dc>MO!bdebff0DE!1c3f9e4nopqrstux!0f5a3cUvwy!5b2bb0@/4fd08a!ffc2dc5789GI!bdebff>MO!c9f7dc0DE!0f5a3c4nopqrstux!8a1230Uvwy!1c3f9e@';

/** Tears, stickers and mufflers. In each are, with an & between them: the name;
 * one digit each in base 16 for the eyes part, the column, if it follows the eyes, one more than the row, the lowest
 * and the highest row and if it needs a head with only hair, and then the sides; the picture, like PICTURES; the looks, like LOOKS; and the rules for the colours, like COLOUR_RULES. SPEC.md says what these are. */
export const MARKS = [
  'crying a river&4111900012&55/65/55/56/55/65/55/56&0001234 010134 020134 1001234 110134 120134 2001234 210134 220134 3001234 310134&2f9bff~a9dcff a9dcff~W',
  'laughing tears&4000800012&5/65/55&0001234 010134 020134 3001234 310134 600134 00056 01056 30056 31056 02056 60056&2f9bff~a9dcff a9dcff~W',
  'trickle&412190012&5/6/5/5/6/5/5/6&0001234 010134 020134 1001234 110134 2001234 210134 3001234 310134&2f9bff~a9dcff a9dcff~W',
  'big tear&402180012&.5/55/65&0001234 010134 020134 2001234 210134&2f9bff~a9dcff a9dcff~W',
  'sweat drop&41010012&.5/555/556&0001234 00101234 010134 0110134 020134 0210134 1001234 10101234 110134 1110134 120134 1210134 2001234 20101234 210134 2110134 220134 2210134 3001234 30101234 310134 3110134&2f9bff!a9dcff045789>@DEMO!1b6fe0Uvwy a9dcff!ffffff045789>@DEMO',
  'flower sticker&510290012&.5/565/.5&0001234 010134 020134 1001234 110134 120134 2001234 210134 220134 3001234 310134 600134&f0408a~/7a4de0~/2f7bff~ ffd84d/ffd84d/W',
  'heart sticker&510290012&5.5/555/.5&0001234 010134 020134 1001234 110134 120134 2001234 210134 220134 3001234 310134 600134&e5383b~/f0408a~/7a4de0~',
  'face paint&5112a000&55&1001234 2001234 3001234&d81b1b~/1f5fe0~/14803c~',
  'knitted muffler&6003a901&555655565556/556555655565/565556555655&0001 00101 0101 01101 0201 02101 2001 20101 2101 21101 2201 22101&e23b3b!a82432078>@DEMO!6b0f1e59GInoprt!ff8a7aqs/2c6be0!1c489e015789<>BDEFGIMOQ!13265eSnopqrt!5aa9ffs/1f8a5b!14603f05789>@DEMO!0a3a26GInoprt!4fd08aqs/7a45d6!54289e125789<>BFGIMOQSor!33135fnpqt!a27bf0sv/ee5a8a!b7346204:=?@ACDEJKLNPT!701a3c<BFGoprt!ff8fbdnq a82432!6b0f1e078>@DEMO!e23b3bqs/1c489e!13265e015789<>BDEFGIMOQ!2c6be0s/14603f!0a3a2605789>@DEMO!1f8a5bqs/54289e!33135f125789<>BFGIMOQSor!7a45d6sv/b73462!701a3c04:=?@ACDEJKLNPT!ee5a8anq',
  'knitted muffler&6003a911&555655565556/556555655565/565556555655&1001 10101 1101 11101 1201 12101 3001 30101 3101 31101 6001 6011 4101 4111 4201 4211 5101 5111 5201 5211&e23b3b!a82432078>@DEMO!6b0f1e59GInoprt!ff8a7aqs/2c6be0!1c489e015789<>BDEFGIMOQ!13265eSnopqrt!5aa9ffs/1f8a5b!14603f05789>@DEMO!0a3a26GInoprt!4fd08aqs/7a45d6!54289e125789<>BFGIMOQSor!33135fnpqt!a27bf0sv/ee5a8a!b7346204:=?@ACDEJKLNPT!701a3c<BFGoprt!ff8fbdnq a82432!6b0f1e078>@DEMO!e23b3bqs/1c489e!13265e015789<>BDEFGIMOQ!2c6be0s/14603f!0a3a2605789>@DEMO!1f8a5bqs/54289e!33135f125789<>BFGIMOQSor!7a45d6sv/b73462!701a3c04:=?@ACDEJKLNPT!ee5a8anq',
  'knitted muffler&6004a911&555655565556/556555655565/565556555655&000234 001234 01034 01134 02034 02134 200234 201234 21034 21134 22034 22134&e23b3b!a82432078>@DEMO!6b0f1e59GInoprt!ff8a7aqs/2c6be0!1c489e015789<>BDEFGIMOQ!13265eSnopqrt!5aa9ffs/1f8a5b!14603f05789>@DEMO!0a3a26GInoprt!4fd08aqs/7a45d6!54289e125789<>BFGIMOQSor!33135fnpqt!a27bf0sv/ee5a8a!b7346204:=?@ACDEJKLNPT!701a3c<BFGoprt!ff8fbdnq a82432!6b0f1e078>@DEMO!e23b3bqs/1c489e!13265e015789<>BDEFGIMOQ!2c6be0s/14603f!0a3a2605789>@DEMO!1f8a5bqs/54289e!33135f125789<>BFGIMOQSor!7a45d6sv/b73462!701a3c04:=?@ACDEJKLNPT!ee5a8anq',
  'muffler up to the nose&70029801&555555555555/555555555555/666666666666/555555555555&0000 0100 0200 2000 2100 2200&e23b3b!a82432078>@DEMO!6b0f1e59GInoprt!ff8a7aqs/2c6be0!1c489e015789<>BDEFGIMOQ!13265eSnopqrt!5aa9ffs/1f8a5b!14603f05789>@DEMO!0a3a26GInoprt!4fd08aqs/7a45d6!54289e125789<>BFGIMOQSor!33135fnpqt!a27bf0sv/ee5a8a!b7346204:=?@ACDEJKLNPT!701a3c<BFGoprt!ff8fbdnq a82432!6b0f1e078>@DEMO!e23b3bqs/1c489e!13265e015789<>BDEFGIMOQ!2c6be0s/14603f!0a3a2605789>@DEMO!1f8a5bqs/54289e!33135f125789<>BFGIMOQSor!7a45d6sv/b73462!701a3c04:=?@ACDEJKLNPT!ee5a8anq',
  'muffler up to the nose&70029811&555555555555/555555555555/666666666666/555555555555&1000 1100 1200 3000 3100 4100 4200 5100 5200 6000&e23b3b!a82432078>@DEMO!6b0f1e59GInoprt!ff8a7aqs/2c6be0!1c489e015789<>BDEFGIMOQ!13265eSnopqrt!5aa9ffs/1f8a5b!14603f05789>@DEMO!0a3a26GInoprt!4fd08aqs/7a45d6!54289e125789<>BFGIMOQSor!33135fnpqt!a27bf0sv/ee5a8a!b7346204:=?@ACDEJKLNPT!701a3c<BFGoprt!ff8fbdnq a82432!6b0f1e078>@DEMO!e23b3bqs/1c489e!13265e015789<>BDEFGIMOQ!2c6be0s/14603f!0a3a2605789>@DEMO!1f8a5bqs/54289e!33135f125789<>BFGIMOQSor!7a45d6sv/b73462!701a3c04:=?@ACDEJKLNPT!ee5a8anq',
  'muffler with a hanging end&800298012&555555555555/666666655566/555555655565/555555677765&0000 0100 0200 2000 2100 2200&e23b3b!a82432078>@DEMO!6b0f1e59GInoprt!ff8a7aqs/2c6be0!1c489e015789<>BDEFGIMOQ!13265eSnopqrt!5aa9ffs/1f8a5b!14603f05789>@DEMO!0a3a26GInoprt!4fd08aqs/7a45d6!54289e125789<>BFGIMOQSor!33135fnpqt!a27bf0sv/ee5a8a!b7346204:=?@ACDEJKLNPT!701a3c<BFGoprt!ff8fbdnq a82432!6b0f1e078>@DEMO!e23b3bqs/1c489e!13265e015789<>BDEFGIMOQ!2c6be0s/14603f!0a3a2605789>@DEMO!1f8a5bqs/54289e!33135f125789<>BFGIMOQSor!7a45d6sv/b73462!701a3c04:=?@ACDEJKLNPT!ee5a8anq ffe9d6/ffd23f/f5f0dc/ffb3d0/fff0f4',
  'muffler with a hanging end&800298112&555555555555/666666655566/555555655565/555555677765&1000 1100 1200 3000 3100 4100 4200 5100 5200 6000&e23b3b!a82432078>@DEMO!6b0f1e59GInoprt!ff8a7aqs/2c6be0!1c489e015789<>BDEFGIMOQ!13265eSnopqrt!5aa9ffs/1f8a5b!14603f05789>@DEMO!0a3a26GInoprt!4fd08aqs/7a45d6!54289e125789<>BFGIMOQSor!33135fnpqt!a27bf0sv/ee5a8a!b7346204:=?@ACDEJKLNPT!701a3c<BFGoprt!ff8fbdnq a82432!6b0f1e078>@DEMO!e23b3bqs/1c489e!13265e015789<>BDEFGIMOQ!2c6be0s/14603f!0a3a2605789>@DEMO!1f8a5bqs/54289e!33135f125789<>BFGIMOQSor!7a45d6sv/b73462!701a3c04:=?@ACDEJKLNPT!ee5a8anq ffe9d6/ffd23f/f5f0dc/ffb3d0/fff0f4',
];

/** How many sets of designs there are. */
export const NEWEST_SET = 1;

/** The set for a call that does not ask for one. It stays the same until a new major version. */
export const DEFAULT_SET = 1;

/** How many different Peeks there are. */
export const PEEK_COUNT = 839098452;

/** For each set, how many of 10,000 texts, and of 10,000 ids that count up, get each kind. */
export const CHANCES = [
  [4928, 300, 1080, 350, 850, 400, 650, 100, 200, 100, 60, 40, 50, 160, 60, 40, 250, 100, 2, 40, 90, 60, 40, 9, 15, 5, 10, 11],
];

/** A block is one drawing in a range of colour pairs. They are in the order of their numbers.
 * Ones in a row that differ only in what they wear are a group. One digit per group for its pose, wear, head and eyes. */
export const BLOCK_PARTS = [
  '0000000000000000000011220000000000001122112200000000000000012112211112222000000000000120120000000000000000000000001201233333333333000000000012',
  '0000001111000000000000000000000000001111111111000000222222222222222222222000011000000001111220000000000000000000011122200001122222000000222222',
  '0000110001333333001111110122222222010000010100333333000011000000000110011001100333333110000003333332222222222222000000000110000001222222000000',
  '0011010100000111676701013301010101880101000067666777010000111010100000000454545444555333338673338883333666777888222222201010101100444555345833',
];

/** What the blocks of each group wear, one character each, counting from the character 0. A slash is nothing, a dot is a
 * cat mouth, and - , + * are the four in DYED. The four after those are the kinds of tape. */
export const BLOCK_THINGS =
  '/ . / . / / 3456789:HI 3456789:HI NOP NOP )( \' & )( \' & / / / / / / / / / / - - , , + + * * / / 3456789:HI 3456789:HI 3456789:HI 3456789:HI NOP NOP NOP NOP 3456789:HI 3456789:HI )( \' & )( \' & ;<=>?@ABCDEFGJKLM ;<=>?@ABCDEFGJKLM 01Q R 01Q R 2 2 2 ;<=>?@ABCDEFGJKLM ;<=>?@ABCDEFGJKLM ;<=>?@ABCDEFGJKLM ;<=>?@ABCDEFGJKLM 01Q R 01Q R 01Q R 01Q R / / / / 3456789:HI 3456789:HI )( \' & )( \' & / / 3456789:HI 3456789:HI 3456789:HI 3456789:HI ;<=>?@ABCDEFGJKLM ;<=>?@ABCDEFGJKLM )( \' & )( \' & - , + * , + * , + * , + * / 3456789:HI 3456789:HI 3456789:HI ;<=>?@ABCDEFGJKLM ;<=>?@ABCDEFGJKLM ;<=>?@ABCDEFGJKLM / / / / 3456789:HI 3456789:HI ;<=>?@ABCDEFGJKLM ;<=>?@ABCDEFGJKLM 2 0 0 , + * , + * ;<=>?@ABCDEFGJKLM ;<=>?@ABCDEFGJKLM ;<=>?@ABCDEFGJKLM ;<=>?@ABCDEFGJKLM ;<=>?@ABCDEFGJKLM ;<=>?@ABCDEFGJKLM';

/** Which kind each group is. All faces of a kind are equally likely. One character per group, counting from the character 0. */
export const BLOCK_KINDS =
  '000011223344444455556666778899::;;<<========>>??????@@AAAABBBCCCCCCCCCCCCDDDDEEEEEEEEFFFFFFFFFFFFFFFFFFFFFFFFFFFGGGGGGGHHHHIIIIIIIJJJJJJKKKKKK';

/** The number of faces of each block in a group, for each variant of what it wears, and before POSE_TIMES. */
export const BLOCK_FACES = [
  68796, 15072, 18144, 5024, 5838, 1680, 8896, 2560, 2826, 126, 71168, 17792, 71168, 20480, 5120, 20480, 22365, 5040, 2520, 840,
  5838, 1680, 5838, 1680, 1256, 168, 325260, 93600, 72280, 20800, 14456, 4160, 7228, 2080, 10080, 1680, 1807, 520, 1807, 520,
  2826, 126, 2826, 126, 1170, 390, 9360, 2160, 9360, 3120, 720, 3120, 1807, 520, 2826, 5652, 126, 252, 4, 4,
  4, 1807, 520, 1807, 520, 2826, 5652, 126, 252, 2826, 5652, 126, 252, 5044, 6708, 8484, 14448, 3939, 6708, 31512,
  7272, 31512, 53664, 12384, 53664, 168, 168, 52, 52, 52, 780, 1170, 390, 416, 96, 416, 6240, 1440, 6240, 9360,
  2080, 416, 208, 184600, 36920, 18460, 41600, 8320, 4160, 83200, 16640, 8320, 466, 13, 13, 13, 13, 13, 13, 108,
  72, 252, 168, 1001, 520, 1001, 520, 4, 27, 63, 201760, 40352, 20176, 268320, 53664, 26832, 52, 3939, 6708, 780,
  52, 52,
];

/** How many times as many faces each pose has: turned to two sides, or from two sides with a hand or without. */
export const POSE_TIMES = [1, 2, 1, 4];

/** How many groups in a row have this set, this first pair, this many pairs, and this many that can be given by name. */
export const BLOCK_RUNS = [
  [26, 1, 0, 392, 380],
  [8, 1, 274, 118, 106],
  [2, 1, 0, 392, 380],
  [16, 1, 274, 118, 106],
  [9, 1, 0, 392, 380],
  [12, 1, 274, 118, 106],
  [4, 1, 0, 392, 380],
  [42, 1, 274, 118, 106],
  [4, 1, 0, 392, 380],
  [19, 1, 274, 118, 106],
] as const;

/** The stars of each pose, wear, head and eyes. */
export const STARS = [[0, 1, 1, 5], [0, 1, 3], [0, 0, 2, 1], [0, 0, 5, 2, 3, 3, 1, 1, 2]];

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
  { name: 'Front', chance: 912.2092, stars: 0 },
  { name: 'Turned', chance: 57.1939, stars: 1 },
  { name: 'Hanging', chance: 28.5969, stars: 1 },
  { name: 'Stepping in', chance: 2, stars: 5 },
];

/** How special the thing is that a Peek wears. */
export const WEAR: readonly Part[] = [
  { name: 'Nothing', chance: 789.7612, stars: 0 },
  { name: 'Something small', chance: 168.7379, stars: 1 },
  { name: 'Something special', chance: 41.5009, stars: 3 },
];

/** The kinds of head. */
export const HEADS: readonly Part[] = [
  { name: 'Plain hair', chance: 753.0975, stars: 0 },
  { name: 'Ears or a tuft', chance: 110.5572, stars: 0 },
  { name: 'Dyed hair', chance: 44.1886, stars: 2 },
  { name: 'Tape in the hair', chance: 92.1566, stars: 1 },
];

/** The kinds of eyes, and what is around them. */
export const EYES: readonly Part[] = [
  { name: 'Both open', chance: 723.9428, stars: 0 },
  { name: 'Wink or twitch', chance: 189.0572, stars: 0 },
  { name: 'Boom', chance: 0.9, stars: 5 },
  { name: 'UwU', chance: 10.1684, stars: 2 },
  { name: 'Tears', chance: 6.5317, stars: 3 },
  { name: 'Cheek sticker', chance: 10.4749, stars: 3 },
  { name: 'Knitted muffler', chance: 42.0352, stars: 1 },
  { name: 'Muffler up to the nose', chance: 10.6724, stars: 1 },
  { name: 'Muffler with a hanging end', chance: 6.2175, stars: 2 },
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
  { name: 'Common', chance: 522.8, room: 43530520 },
  { name: 'Uncommon', chance: 333, room: 266823460 },
  { name: 'Rare', chance: 81, room: 106945668 },
  { name: 'Epic', chance: 58.2, room: 211622050 },
  { name: 'Mythic', chance: 5, room: 152390346 },
];

/** A walk goes over all Peeks of one set, kind and range of colours. Every step changes the face and the hair.
 * The numbers are: set, kind, firstPair, pairs, pairStep, faceStep. */
export const WALKS = [
  [1, 0, 0, 380, 227, 66153],
  [1, 1, 0, 380, 227, 4649],
  [1, 2, 0, 380, 227, 184085],
  [1, 3, 0, 380, 227, 32843],
  [1, 4, 0, 380, 227, 184085],
  [1, 5, 0, 380, 227, 19016],
  [1, 6, 0, 380, 227, 13939],
  [1, 7, 0, 380, 227, 881],
  [1, 8, 274, 106, 31, 258871],
  [1, 9, 274, 106, 31, 57527],
  [1, 10, 274, 106, 31, 11507],
  [1, 11, 274, 106, 31, 5753],
  [1, 12, 0, 380, 227, 7271],
  [1, 13, 274, 106, 31, 210697],
  [1, 14, 274, 106, 31, 25067],
  [1, 15, 274, 106, 31, 24919],
  [1, 16, 0, 380, 227, 53212],
  [1, 17, 0, 380, 227, 21893],
  [1, 18, 0, 380, 227, 31],
  [1, 19, 274, 106, 31, 225316],
  [1, 20, 0, 380, 227, 21439],
  [1, 21, 274, 106, 31, 341161],
  [1, 22, 274, 106, 31, 321193],
  [1, 23, 274, 106, 31, 2313],
  [1, 24, 0, 380, 227, 1483],
  [1, 25, 274, 106, 31, 237143],
  [1, 26, 274, 106, 31, 377683],
  [1, 27, 274, 106, 31, 266061],
] as const;
