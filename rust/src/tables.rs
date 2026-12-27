// Written by design/settle.mjs. Do not change it by hand.

use crate::{Accessory, Block, Extra, Mark, Over, Part, Rank, Tape, Track, Walk};

/// The starting number. It goes in front of every text before hashing.
pub(crate) const SALT: &str = "v700160:";

/// Hair, face, ink, cheek and tongue of every pair.
pub(crate) static COLOURS: [[u32; 5]; 127] = [
    [0xff8468, 0xfff3e4, 0x472731, 0xff86a0, 0xff5f86],
    [0xff8468, 0xffe9a8, 0x472731, 0xff86a0, 0xff5f86],
    [0xe5492f, 0xfff3e4, 0x411a24, 0xff86a0, 0xff5f86],
    [0xe5492f, 0xffdac6, 0x411a24, 0xff6b8e, 0xff5f86],
    [0xe5492f, 0xffe9a8, 0x411a24, 0xff86a0, 0xff5f86],
    [0xe5492f, 0xffd3e0, 0x411a24, 0xff6b8e, 0xff5f86],
    [0xc9522f, 0xfff3e4, 0x3b1c24, 0xff86a0, 0xff5f86],
    [0xc9522f, 0xffdac6, 0x3b1c24, 0xff6b8e, 0xff5f86],
    [0xc9522f, 0xffe9a8, 0x3b1c24, 0xff86a0, 0xff5f86],
    [0xc9522f, 0xffc9a3, 0x3b1c24, 0xff6b8e, 0xff5f86],
    [0xc9522f, 0xc4f0d6, 0x3b1c24, 0xff86a0, 0xff5f86],
    [0x7e4828, 0xfff3e4, 0x2b1a23, 0xff86a0, 0xff5f86],
    [0x7e4828, 0xffdac6, 0x2b1a23, 0xff6b8e, 0xff5f86],
    [0x7e4828, 0xffe9a8, 0x2b1a23, 0xff86a0, 0xff5f86],
    [0x7e4828, 0xffc9a3, 0x2b1a23, 0xff6b8e, 0xff5f86],
    [0x7e4828, 0xffd3e0, 0x2b1a23, 0xff6b8e, 0xff5f86],
    [0x5e3524, 0xffdac6, 0x241622, 0xff6b8e, 0xff5f86],
    [0x5e3524, 0xffc9a3, 0x241622, 0xff6b8e, 0xff5f86],
    [0x5e3524, 0xffe9a8, 0x241622, 0xff86a0, 0xff5f86],
    [0x5e3524, 0xc4f0d6, 0x241622, 0xff86a0, 0xff5f86],
    [0x5e3524, 0xc3ddff, 0x241622, 0xff86a0, 0xff5f86],
    [0xd98a00, 0xfff3e4, 0x3f291a, 0xff86a0, 0xff5f86],
    [0xd98a00, 0xffe9a8, 0x3f291a, 0xff86a0, 0xff5f86],
    [0x55751c, 0xfff3e4, 0x222420, 0xff86a0, 0xff5f86],
    [0x55751c, 0xe6f4b4, 0x222420, 0xff86a0, 0xff5f86],
    [0x55751c, 0xffe9a8, 0x222420, 0xff86a0, 0xff5f86],
    [0x55751c, 0xffdac6, 0x222420, 0xff6b8e, 0xff5f86],
    [0x1f5b49, 0xa8e6c4, 0x161e2a, 0xff86a0, 0xff5f86],
    [0x1f5b49, 0xfff3e4, 0x161e2a, 0xff86a0, 0xff5f86],
    [0x1f5b49, 0xffe9a8, 0x161e2a, 0xff86a0, 0xff5f86],
    [0x1f5b49, 0xffdac6, 0x161e2a, 0xff6b8e, 0xff5f86],
    [0x1f5b49, 0xe6f4b4, 0x161e2a, 0xff86a0, 0xff5f86],
    [0x1f7d5c, 0xc4f0d6, 0x16262e, 0xff86a0, 0xff5f86],
    [0x1f7d5c, 0xfff3e4, 0x16262e, 0xff86a0, 0xff5f86],
    [0x1f7d5c, 0xe6f4b4, 0x16262e, 0xff86a0, 0xff5f86],
    [0x1f7d5c, 0xffe9a8, 0x16262e, 0xff86a0, 0xff5f86],
    [0x1f7d5c, 0xffd3e0, 0x16262e, 0xff6b8e, 0xff5f86],
    [0x0f7c78, 0xbdefea, 0x122634, 0xff86a0, 0xff5f86],
    [0x0f7c78, 0xfff3e4, 0x122634, 0xff86a0, 0xff5f86],
    [0x0f7c78, 0xffe9a8, 0x122634, 0xff86a0, 0xff5f86],
    [0x0f7c78, 0xffdac6, 0x122634, 0xff6b8e, 0xff5f86],
    [0x0f7c78, 0xc4f0d6, 0x122634, 0xff86a0, 0xff5f86],
    [0x2f62d6, 0xc3ddff, 0x192049, 0xff86a0, 0xff5f86],
    [0x2f62d6, 0xfff3e4, 0x192049, 0xff86a0, 0xff5f86],
    [0x2f62d6, 0xffe9a8, 0x192049, 0xff86a0, 0xff5f86],
    [0x2f62d6, 0xffdac6, 0x192049, 0xff6b8e, 0xff5f86],
    [0x2f62d6, 0xded3ff, 0x192049, 0xff86a0, 0xff5f86],
    [0x3f6fe8, 0xfff3e4, 0x1d234d, 0xff86a0, 0xff5f86],
    [0x3f6fe8, 0xc3ddff, 0x1d234d, 0xff86a0, 0xff5f86],
    [0x3f6fe8, 0xffe9a8, 0x1d234d, 0xff86a0, 0xff5f86],
    [0x3f6fe8, 0xffd3e0, 0x1d234d, 0xff6b8e, 0xff5f86],
    [0x212c4f, 0xc3ddff, 0x16142b, 0xff86a0, 0xff5f86],
    [0x212c4f, 0xffdac6, 0x16142b, 0xff6b8e, 0xff5f86],
    [0x212c4f, 0xffe9a8, 0x16142b, 0xff86a0, 0xff5f86],
    [0x212c4f, 0xffd3e0, 0x16142b, 0xff6b8e, 0xff5f86],
    [0x212c4f, 0xded3ff, 0x16142b, 0xff86a0, 0xff5f86],
    [0x2c4a7c, 0xc3ddff, 0x191b35, 0xff86a0, 0xff5f86],
    [0x2c4a7c, 0xffc9a3, 0x191b35, 0xff6b8e, 0xff5f86],
    [0x2c4a7c, 0xfff3e4, 0x191b35, 0xff86a0, 0xff5f86],
    [0x2c4a7c, 0xc4f0d6, 0x191b35, 0xff86a0, 0xff5f86],
    [0x6c44cc, 0xded3ff, 0x271947, 0xff86a0, 0xff5f86],
    [0x6c44cc, 0xfff3e4, 0x271947, 0xff86a0, 0xff5f86],
    [0x6c44cc, 0xffe9a8, 0x271947, 0xff86a0, 0xff5f86],
    [0x6c44cc, 0xffd3e0, 0x271947, 0xff6b8e, 0xff5f86],
    [0x6c44cc, 0xc4f0d6, 0x271947, 0xff86a0, 0xff5f86],
    [0x4c2f70, 0xded3ff, 0x201533, 0xff86a0, 0xff5f86],
    [0x4c2f70, 0xffd3e0, 0x201533, 0xff6b8e, 0xff5f86],
    [0x4c2f70, 0xffc9a3, 0x201533, 0xff6b8e, 0xff5f86],
    [0x4c2f70, 0xffdac6, 0x201533, 0xff6b8e, 0xff5f86],
    [0x4c2f70, 0xbdefea, 0x201533, 0xff86a0, 0xff5f86],
    [0xdb3f6e, 0xffd3e0, 0x3f1832, 0xff6b8e, 0xff5f86],
    [0xdb3f6e, 0xfff3e4, 0x3f1832, 0xff86a0, 0xff5f86],
    [0xdb3f6e, 0xffe9a8, 0x3f1832, 0xff86a0, 0xff5f86],
    [0xdb3f6e, 0xffdac6, 0x3f1832, 0xff6b8e, 0xff5f86],
    [0xdb3f6e, 0xc3ddff, 0x3f1832, 0xff86a0, 0xff5f86],
    [0x2b2f3a, 0xc4f0d6, 0x191527, 0xff86a0, 0xff5f86],
    [0x2b2f3a, 0xded3ff, 0x191527, 0xff86a0, 0xff5f86],
    [0x2b2f3a, 0xfff3e4, 0x191527, 0xff86a0, 0xff5f86],
    [0x2b2f3a, 0xbdefea, 0x191527, 0xff86a0, 0xff5f86],
    [0x2b2f3a, 0xffc9a3, 0x191527, 0xff6b8e, 0xff5f86],
    [0xf0588e, 0xfff3e4, 0x441e39, 0xff86a0, 0xff5f86],
    [0xf0588e, 0xffd3e0, 0x441e39, 0xff6b8e, 0xff5f86],
    [0xf0588e, 0xffe9a8, 0x441e39, 0xff86a0, 0xff5f86],
    [0x8c2f4b, 0xffd3e0, 0x2e152b, 0xff6b8e, 0xff5f86],
    [0x8c2f4b, 0xfff3e4, 0x2e152b, 0xff86a0, 0xff5f86],
    [0x8c2f4b, 0xffdac6, 0x2e152b, 0xff6b8e, 0xff5f86],
    [0x8c2f4b, 0xffe9a8, 0x2e152b, 0xff86a0, 0xff5f86],
    [0xa63d9b, 0xffd3e0, 0x34183c, 0xff6b8e, 0xff5f86],
    [0xa63d9b, 0xded3ff, 0x34183c, 0xff86a0, 0xff5f86],
    [0xa63d9b, 0xfff3e4, 0x34183c, 0xff86a0, 0xff5f86],
    [0xa63d9b, 0xffe9a8, 0x34183c, 0xff86a0, 0xff5f86],
    [0x3b3fa8, 0xded3ff, 0x1c183f, 0xff86a0, 0xff5f86],
    [0x3b3fa8, 0xc3ddff, 0x1c183f, 0xff86a0, 0xff5f86],
    [0x3b3fa8, 0xffd3e0, 0x1c183f, 0xff6b8e, 0xff5f86],
    [0x3b3fa8, 0xffe9a8, 0x1c183f, 0xff86a0, 0xff5f86],
    [0x1b8fa8, 0xbdefea, 0x152a3f, 0xff86a0, 0xff5f86],
    [0x1b8fa8, 0xfff3e4, 0x152a3f, 0xff86a0, 0xff5f86],
    [0x1b8fa8, 0xffe9a8, 0x152a3f, 0xff86a0, 0xff5f86],
    [0x1b8fa8, 0xffd3e0, 0x152a3f, 0xff6b8e, 0xff5f86],
    [0x3e8e41, 0xe6f4b4, 0x1d2a28, 0xff86a0, 0xff5f86],
    [0x3e8e41, 0xfff3e4, 0x1d2a28, 0xff86a0, 0xff5f86],
    [0x3e8e41, 0xffe9a8, 0x1d2a28, 0xff86a0, 0xff5f86],
    [0x3e8e41, 0xffdac6, 0x1d2a28, 0xff6b8e, 0xff5f86],
    [0x5a6472, 0xc3ddff, 0x232033, 0xff86a0, 0xff5f86],
    [0x5a6472, 0xfff3e4, 0x232033, 0xff86a0, 0xff5f86],
    [0x5a6472, 0xc4f0d6, 0x232033, 0xff86a0, 0xff5f86],
    [0x5a6472, 0xffd3e0, 0x232033, 0xff6b8e, 0xff5f86],
    [0xb8336a, 0xffdac6, 0x381631, 0xff6b8e, 0xff5f86],
    [0xb8336a, 0xfff3e4, 0x381631, 0xff86a0, 0xff5f86],
    [0xb8336a, 0xded3ff, 0x381631, 0xff86a0, 0xff5f86],
    [0xb8336a, 0xbdefea, 0x381631, 0xff86a0, 0xff5f86],
    [0x14505c, 0xa8e6c4, 0x141c2e, 0xff86a0, 0xff5f86],
    [0x14505c, 0xffc9a3, 0x141c2e, 0xff6b8e, 0xff5f86],
    [0x14505c, 0xffe9a8, 0x141c2e, 0xff86a0, 0xff5f86],
    [0x14505c, 0xbdefea, 0x141c2e, 0xff86a0, 0xff5f86],
    [0xc3ddff, 0x2f62d6, 0xc3ddff, 0x6087df, 0x6087df],
    [0xffd3e0, 0xdb3f6e, 0xffd3e0, 0xe36d90, 0xe36d90],
    [0xc4f0d6, 0x1f7d5c, 0xc4f0d6, 0x549c83, 0x549c83],
    [0xded3ff, 0x6c44cc, 0xded3ff, 0x8f70d8, 0x8f70d8],
    [0xffdac6, 0xc9522f, 0xffdac6, 0xd57b60, 0xd57b60],
    [0xffe9a8, 0x7e4828, 0xffe9a8, 0x9c735b, 0x9c735b],
    [0xbdefea, 0x0f7c78, 0xbdefea, 0x489b98, 0x489b98],
    [0xffd25e, 0x212c4f, 0xffd25e, 0x565e79, 0x565e79],
    [0xffa6c9, 0x4c2f70, 0xffa6c9, 0x766092, 0x766092],
    [0xff8468, 0x212c4f, 0xff8468, 0x565e79, 0x565e79],
    [0xffcb47, 0x2b2f3a, 0xffcb47, 0x5d6069, 0x5d6069],
    [0xcdbbff, 0x2b2f3a, 0xcdbbff, 0x5d6069, 0x5d6069],
];

/// The row where the face starts, for each column. These are for a Peek that wears nothing.
pub(crate) static HAIRCUTS: [&[u8; 12]; 123] = [
    b"554444444455", b"665555555566", b"776666666677", b"555443344555", b"666554455666", b"777665566777",
    b"555544433334", b"666655544445", b"777766655556", b"433334445555", b"544445556666", b"655556667777",
    b"544333333445", b"655444444556", b"766555555667", b"555432234555", b"666543345666", b"777654456777",
    b"554433445544", b"665544556655", b"776655667766", b"455445544554", b"566556655665", b"677667766776",
    b"333345543333", b"444456654444", b"555567765555", b"234444444432", b"345555555543", b"456666666654",
    b"333344445555", b"444455556666", b"555566667777", b"555544443333", b"666655554444", b"777766665555",
    b"333333555555", b"444444666666", b"555555777777", b"555555333333", b"666666444444", b"777777555555",
    b"444432234444", b"555543345555", b"666654456666", b"333444455566", b"444555566677", b"666555444333",
    b"777666555444", b"545454545454", b"656565656565", b"767676767676", b"655544445556", b"766655556667",
    b"877766667778", b"444556655444", b"555667766555", b"665544444444", b"776655555555", b"444444445566",
    b"555555556677", b"433455554334", b"544566665445", b"655677776556", b"554455445544", b"665566556655",
    b"776677667766", b"544455554445", b"655566665556", b"766677776667", b"322233444555", b"433344555666",
    b"544455666777", b"555444332223", b"666555443334", b"777666554445", b"443333333344", b"654433334456",
    b"765544445567", b"876655556678", b"555666666555", b"666777777666", b"554433334455", b"665544445566",
    b"776655556677", b"433344443334", b"554444554444", b"665555665555", b"776666776666", b"333455554333",
    b"444566665444", b"555677776555", b"544433334445", b"455544445554", b"566655556665", b"677766667776",
    b"344455554443", b"455566665554", b"566677776665", b"553333335555", b"664444446666", b"775555557777",
    b"444333444555", b"555444555666", b"666555666777", b"554455554455", b"665566665566", b"776677776677",
    b"665433334566", b"776544445677", b"433455543344", b"544566654455", b"655677765566", b"555433455543",
    b"666544566654", b"777655677765", b"345554455543", b"456665566654", b"567776677765", b"556644446655",
    b"667755557766", b"445566554433", b"556677665544",
];

/// The same for the haircuts that came later. The eyes keep one more column away from these.
pub(crate) static MORE_HAIRCUTS: [&[u8; 12]; 64] = [
    b"223344556666", b"334455667777", b"666655443322", b"777766554433", b"222444446666", b"333555557777",
    b"666644444222", b"777755555333", b"333333335666", b"444444446777", b"666533333333", b"777644444444",
    b"345634563456", b"456745674567", b"654365436543", b"765476547654", b"354635364545", b"465746475656",
    b"545463536453", b"656574647564", b"462546254625", b"573657365736", b"526452645264", b"637563756375",
    b"553355335533", b"664466446644", b"775577557755", b"335533553355", b"446644664466", b"557755775577",
    b"336633336633", b"447744447744", b"455664455664", b"566775566775", b"466554466554", b"577665577665",
    b"345543345543", b"456654456654", b"567765567765", b"777774477777", b"552255555555", b"663366666666",
    b"774477777777", b"555555552255", b"666666663366", b"777777774477", b"333663333333", b"444774444444",
    b"333333366333", b"444444477444", b"222222345653", b"333333456764", b"356543222222", b"467654333333",
    b"555525552555", b"666636663666", b"777747774777", b"555255525555", b"666366636666", b"777477747777",
    b"666654322222", b"777765433333", b"222223456666", b"333334567777",
];

/// The ones of both that leave room for any eyes above a muffler.
pub(crate) static MUFFLER_HAIRCUTS: [&[u8; 12]; 47] = [
    b"554444444455", b"555443344555", b"555544433334", b"433334445555", b"544333333445", b"655444444556",
    b"555432234555", b"554433445544", b"455445544554", b"333345543333", b"234444444432", b"345555555543",
    b"333344445555", b"555544443333", b"333333555555", b"555555333333", b"444432234444", b"555543345555",
    b"545454545454", b"655544445556", b"433455554334", b"554455445544", b"544455554445", b"322233444555",
    b"555444332223", b"443333333344", b"654433334456", b"554433334455", b"433344443334", b"554444554444",
    b"333455554333", b"544433334445", b"455544445554", b"344455554443", b"553333335555", b"444333444555",
    b"554455554455", b"433455543344", b"555433455543", b"345554455543", b"553355335533", b"335533553355",
    b"345543345543", b"552255555555", b"555555552255", b"555525552555", b"555255525555",
];

/// The same for heads that can wear glasses, without ears or tufts and with them. The last also wear nothing.
pub(crate) static HEAD_SHAPES: [&[&[u8; 12]]; 2] = [
    &[
        b"665555555566", b"666554455666", b"666655544445", b"544445556666", b"655444444556", b"666543345666",
        b"665544556655", b"566556655665", b"444456654444", b"345555555543", b"444455556666", b"666655554444",
        b"444444666666", b"666666444444", b"555543345555",
    ],
    &[
        b"533555555335", b"533355555555", b"555555553335", b"654333333456", b"543345543345", b"534555555435",
        b"551155551155", b"551155553355", b"544554455445", b"553553355355", b"555552255555", b"533355553335",
        b"755433334557", b"433345555555",
    ],
];

/// From this eared head on, the eyes stay below the ears.
pub(crate) const FIRST_HIGH_HEAD: usize = 3;

/// Stepping in from the left, for the first 10 columns, without ears or tufts and with them.
pub(crate) static STEP_SHAPES: [&[&[u8; 10]]; 2] = [
    &[
        b"4332222334", b"4333333334", b"4322223345",
    ],
    &[
        b"3113331134", b"2133333124", b"3223223223", b"3300330033", b"4333123334", b"3113333334",
        b"3212222123",
    ],
];

/// Under an accessory.
pub(crate) static CUTS: [&[u8; 12]; 6] = [
    b"766555555667", b"666665555555", b"555555566666", b"555566665555", b"566556655665", b"665566665566",
];

/// Eyes, gap, cheeks and mouth, for each choice of eyes.
pub(crate) static LOOKS: [&[[u8; 4]]; 4] = [
    &[
        [0, 0, 0, 1], [0, 0, 0, 2], [0, 0, 0, 3], [0, 0, 0, 4], [0, 0, 1, 0], [0, 0, 1, 1], [0, 0, 1, 2], [0, 0, 1, 3],
        [0, 0, 1, 4], [0, 1, 0, 1], [0, 1, 0, 3], [0, 1, 0, 4], [0, 1, 1, 0], [0, 1, 1, 1], [0, 1, 1, 3], [0, 1, 1, 4],
        [0, 2, 0, 1], [0, 2, 0, 3], [0, 2, 0, 4], [0, 2, 1, 0], [0, 2, 1, 1], [0, 2, 1, 3], [0, 2, 1, 4], [1, 0, 0, 1],
        [1, 0, 0, 2], [1, 0, 0, 3], [1, 0, 0, 4], [1, 0, 1, 0], [1, 0, 1, 1], [1, 0, 1, 2], [1, 0, 1, 3], [1, 0, 1, 4],
        [1, 1, 0, 1], [1, 1, 0, 3], [1, 1, 0, 4], [1, 1, 1, 0], [1, 1, 1, 1], [1, 1, 1, 3], [1, 1, 1, 4], [1, 2, 0, 1],
        [1, 2, 0, 3], [1, 2, 0, 4], [1, 2, 1, 0], [1, 2, 1, 1], [1, 2, 1, 3], [1, 2, 1, 4], [2, 0, 0, 1], [2, 0, 0, 2],
        [2, 0, 0, 3], [2, 0, 0, 4], [2, 0, 1, 0], [2, 0, 1, 1], [2, 0, 1, 2], [2, 0, 1, 3], [2, 0, 1, 4], [2, 1, 0, 1],
        [2, 1, 0, 3], [2, 1, 0, 4], [2, 1, 1, 0], [2, 1, 1, 1], [2, 1, 1, 3], [2, 1, 1, 4], [2, 2, 0, 1], [2, 2, 0, 3],
        [2, 2, 0, 4], [2, 2, 1, 0], [2, 2, 1, 1], [2, 2, 1, 3], [2, 2, 1, 4], [3, 0, 0, 1], [3, 0, 0, 2], [3, 0, 0, 3],
        [3, 0, 0, 4], [3, 0, 1, 0], [3, 0, 1, 1], [3, 0, 1, 2], [3, 0, 1, 3], [3, 0, 1, 4], [3, 1, 0, 1], [3, 1, 0, 3],
        [3, 1, 0, 4], [3, 1, 1, 0], [3, 1, 1, 1], [3, 1, 1, 3], [3, 1, 1, 4], [6, 0, 0, 1], [6, 0, 0, 3], [6, 0, 0, 4],
        [6, 0, 1, 1], [6, 0, 1, 3], [6, 0, 1, 4], [0, 0, 0, 5], [0, 0, 0, 6], [0, 0, 1, 5], [0, 0, 1, 6], [0, 1, 0, 5],
        [0, 1, 0, 6], [0, 1, 1, 5], [0, 1, 1, 6], [1, 0, 0, 5], [1, 0, 0, 6], [1, 0, 1, 5], [1, 0, 1, 6], [1, 1, 0, 5],
        [1, 1, 0, 6], [1, 1, 1, 5], [1, 1, 1, 6], [2, 0, 0, 5], [2, 0, 0, 6], [2, 0, 1, 5], [2, 0, 1, 6], [2, 1, 0, 5],
        [2, 1, 0, 6], [2, 1, 1, 5], [2, 1, 1, 6], [3, 0, 0, 5], [3, 0, 0, 6], [3, 0, 1, 5], [3, 0, 1, 6], [3, 1, 0, 5],
        [3, 1, 0, 6], [3, 1, 1, 5], [3, 1, 1, 6], [6, 0, 0, 5], [6, 0, 0, 6], [6, 0, 1, 5], [6, 0, 1, 6],
    ],
    &[
        [4, 1, 0, 1], [4, 1, 0, 3], [4, 1, 0, 4], [4, 1, 1, 1], [4, 1, 1, 3], [4, 1, 1, 4], [4, 2, 0, 1], [4, 2, 0, 3],
        [4, 2, 0, 4], [4, 2, 1, 1], [4, 2, 1, 3], [4, 2, 1, 4], [5, 1, 0, 1], [5, 1, 0, 3], [5, 1, 0, 4], [5, 1, 1, 1],
        [5, 1, 1, 3], [5, 1, 1, 4], [5, 2, 0, 1], [5, 2, 0, 3], [5, 2, 0, 4], [5, 2, 1, 1], [5, 2, 1, 3], [5, 2, 1, 4],
    ],
    &[
        [7, 2, 0, 0],
    ],
    &[
        [8, 0, 0, 5], [8, 0, 0, 6], [8, 0, 1, 5], [8, 0, 1, 6],
    ],
];

/// What a Peek can wear. A letter in the picture is a colour of its own, a dot shows what is below.
pub(crate) static ACCESSORIES: [Accessory; 35] = [
    Accessory {
        name: "shades",
        over: Over::CrookedGlasses,
        picture: b"\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            aaaaaaaaaaaa\
            .abaa..abaa.\
            .aaca..aaca.\
            ............\
            ............\
            ............",
        stepping: Some(b"\
            ............\
            ............\
            ............\
            ............\
            ............\
            aaaaaaaaaa..\
            .aba..aba...\
            .aac..aac...\
            ............\
            ............\
            ............\
            ............"),
        variants: &[&[0, 1, 2]],
    },
    Accessory {
        name: "glasses3d",
        over: Over::CrookedGlasses,
        picture: b"\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            aaaaaaaaaaaa\
            abbbaaaaccca\
            abbba..accca\
            aaaaa..aaaaa\
            ............\
            ............",
        stepping: None,
        variants: &[&[1, 3, 4]],
    },
    Accessory {
        name: "ninja",
        over: Over::Nothing,
        picture: b"\
            ............\
            aaaaaaaaaaaa\
            aaaaaaaaaaaa\
            bbbbbbbbbbbb\
            bbbbbbbbbbbb\
            aaaaaaaaaaaa\
            a..........a\
            a..........a\
            a..........a\
            aaaaaaaaaaaa\
            aaaaaaaaaaaa\
            aaaaaaaaaaaa",
        stepping: None,
        variants: &[&[5, 6], &[5, 7], &[5, 8]],
    },
    Accessory {
        name: "bow",
        over: Over::Nothing,
        picture: b"\
            ............\
            ......aa.aa.\
            ......aabaa.\
            ......ab.ba.\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[6, 9], &[7, 10], &[8, 11]],
    },
    Accessory {
        name: "flower",
        over: Over::Nothing,
        picture: b"\
            ............\
            ..a.........\
            .aba........\
            ..a.........\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[6, 12], &[7, 13], &[8, 14]],
    },
    Accessory {
        name: "sprout",
        over: Over::Nothing,
        picture: b"\
            ............\
            ...a...aa...\
            ...aa.aa....\
            .....b......\
            .....b......\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[15, 16], &[17, 18], &[19, 20]],
    },
    Accessory {
        name: "beanie",
        over: Over::Nothing,
        picture: b"\
            .....aa.....\
            ...bbbbbb...\
            ..bbbbbbbb..\
            .bbbbbbbbbb.\
            .cccccccccc.\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[1, 6, 21], &[1, 7, 22], &[1, 8, 23]],
    },
    Accessory {
        name: "headband",
        over: Over::Nothing,
        picture: b"\
            ............\
            ............\
            aaaaaaaaaaaa\
            bbbbbbbbbbbb\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[24, 6], &[25, 7], &[26, 8]],
    },
    Accessory {
        name: "party",
        over: Over::Nothing,
        picture: b"\
            aaaaabbaaaaa\
            aaaaaccaaaaa\
            aaaacddcaaaa\
            aaaaccccaaaa\
            aaaddccddaaa\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[27, 28, 29, 1], &[27, 28, 30, 1], &[27, 28, 31, 1]],
    },
    Accessory {
        name: "chick",
        over: Over::Nothing,
        picture: b"\
            aaaaabbbaaaa\
            aaaaabcbdaaa\
            aababbbbbaaa\
            aabbeebbbaaa\
            aaabbbbbaaaa\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[27, 28, 0, 32, 33]],
    },
    Accessory {
        name: "star",
        over: Over::Nothing,
        picture: b"\
            aaaaaaaabaaa\
            aaaaaaabbbaa\
            aaaaaabbbbba\
            aaaaaaabbbaa\
            aaaaaaababaa\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[27, 28], &[34, 35], &[36, 37]],
    },
    Accessory {
        name: "crown",
        over: Over::Nothing,
        picture: b"\
            ............\
            ..a..aa..a..\
            ..a..aa..a..\
            ..aaabbaaa..\
            ..cccccccc..\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[28, 6, 33], &[28, 7, 33], &[28, 8, 33]],
    },
    Accessory {
        name: "wizard",
        over: Over::Nothing,
        picture: b"\
            aaaaaabbbaaa\
            aaaabbcbbaaa\
            aaabbbbbbaaa\
            aacccddcccaa\
            bbbbbbbbbbbb\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[38, 39, 28, 1], &[40, 41, 28, 1], &[42, 43, 28, 1]],
    },
    Accessory {
        name: "halo",
        over: Over::Nothing,
        picture: b"\
            ....aaaa....\
            ..aa....aa..\
            ....aaaa....\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[28]],
    },
    Accessory {
        name: "flames",
        over: Over::Nothing,
        picture: b"\
            .....a......\
            ...a.ba.a...\
            .a.babb.ba..\
            .babbbbabba.\
            acccccccccca\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[44, 32, 45], &[46, 37, 1]],
    },
    Accessory {
        name: "frog",
        over: Over::Nothing,
        picture: b"\
            abbbaaaabbba\
            abcdaaaadcba\
            bbbbbbbbbbbb\
            bbbbbbbbbbbb\
            beeeeeeeeeeb\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[47, 48, 1, 0, 49]],
    },
    Accessory {
        name: "flowers",
        over: Over::Nothing,
        picture: b"\
            aaaaaaaaaaaa\
            aaaaaaaaaaaa\
            abaaacaaadaa\
            bebfcecfdedf\
            fbfffcfffdff\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[47, 29, 1, 50, 28, 48], &[47, 1, 50, 29, 28, 48], &[47, 50, 29, 1, 28, 48]],
    },
    Accessory {
        name: "propeller",
        over: Over::Nothing,
        picture: b"\
            aabbbccdddaa\
            aaaaaccaaaaa\
            aaaeeddbbaaa\
            aaeeeddbbbaa\
            aeeeeddbbbba\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[51, 52, 53, 28, 30]],
    },
    Accessory {
        name: "cowboy",
        over: Over::Nothing,
        picture: b"\
            aaabbaabbaaa\
            aaabbbbbbaaa\
            aaabbbbbbaaa\
            baaccccccaab\
            bbbbbbbbbbbb\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[54, 55, 56], &[57, 58, 59]],
    },
    Accessory {
        name: "tophat",
        over: Over::Nothing,
        picture: b"\
            aaabbbbbbaaa\
            aaabbbbbbaaa\
            aaabbbbbbaaa\
            aaaccccccaaa\
            abbbbbbbbbba\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[60, 0, 52], &[60, 0, 30], &[60, 0, 28]],
    },
    Accessory {
        name: "cooking pot",
        over: Over::Nothing,
        picture: b"\
            aaaaaaaaaaaa\
            aaaabbbbaaaa\
            aaccdbbbccaa\
            aaaadbbbaaaa\
            aaaeeeeeeaaa\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[61, 62, 63, 64, 65], &[51, 52, 0, 66, 67], &[68, 46, 0, 69, 70]],
    },
    Accessory {
        name: "saucepan",
        over: Over::Nothing,
        picture: b"\
            aaaaaaaaaaaa\
            aaaaaaaaaaaa\
            aaabcccaaaaa\
            aaabcccdddda\
            aaeeeeeeaaaa\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[61, 64, 62, 63, 65], &[51, 66, 52, 0, 67], &[68, 69, 46, 0, 70]],
    },
    Accessory {
        name: "flower pot",
        over: Over::Nothing,
        picture: b"\
            aaaaaaaaaaaa\
            aaaabbbbaaaa\
            aaaacbbbaaaa\
            aaaacbbbaaaa\
            aaaddddddaaa\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[71, 72, 73, 74]],
    },
    Accessory {
        name: "potted plant",
        over: Over::Nothing,
        picture: b"\
            aaaabbabbaaa\
            aaaaabcaaaaa\
            aaaddddddaaa\
            aaaaefffaaaa\
            aaaaefffaaaa\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[71, 48, 49, 74, 73, 72]],
    },
    Accessory {
        name: "sock",
        over: Over::Nothing,
        picture: b"\
            aaaabbbbccaa\
            aaaacbbbccaa\
            aaaabbbaaaaa\
            aaaadddaaaaa\
            aaaabbbaaaaa\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[75, 1, 29, 29], &[75, 1, 31, 45], &[75, 1, 50, 32]],
    },
    Accessory {
        name: "fried egg",
        over: Over::Nothing,
        picture: b"\
            aaaaaaaaaaaa\
            aaaaaaaaaaaa\
            aaabbbbbaaaa\
            aabbcddbbbba\
            abbbdddbbbaa\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[75, 1, 76, 77]],
    },
    Accessory {
        name: "shoe",
        over: Over::Nothing,
        picture: b"\
            aaaaaaaaaaaa\
            aabbbaaaaaaa\
            aacccdcaaaaa\
            aaccccdcccaa\
            aaddddddddda\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[51, 67, 52, 1], &[68, 70, 46, 1], &[60, 78, 0, 1]],
    },
    Accessory {
        name: "upside-down shoe",
        over: Over::Nothing,
        picture: b"\
            aaaaaaaaaaaa\
            aaabbbbbbbba\
            aaaccccbccca\
            aaaccccbaaaa\
            aaaddddaaaaa\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[51, 1, 52, 67], &[68, 1, 46, 70], &[60, 1, 0, 78]],
    },
    Accessory {
        name: "traffic cone",
        over: Over::Nothing,
        picture: b"\
            aaaaabbaaaaa\
            aaaaabbaaaaa\
            aaaaccccaaaa\
            aaaabbbbaaaa\
            aaddddddddaa\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[79, 80, 1, 81]],
    },
    Accessory {
        name: "cat",
        over: Over::Nothing,
        picture: b"\
            aaaaaaaaaaaa\
            abaaaaacaaca\
            baaaaaacccca\
            bacccbccdcda\
            acccbcccccca\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[82, 83, 84, 0], &[85, 86, 87, 45], &[88, 89, 90, 0]],
    },
    Accessory {
        name: "classic shades",
        over: Over::Glasses,
        picture: b"\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            aaaaaaaaaaaa\
            abaaa..abaaa\
            .aaaa..aaaa.\
            ..aa....aa..\
            ............\
            ............",
        stepping: None,
        variants: &[&[91, 92], &[93, 92], &[94, 92], &[95, 92], &[96, 92], &[97, 92]],
    },
    Accessory {
        name: "aviators",
        over: Over::Glasses,
        picture: b"\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            .aaaabbaaaa.\
            acaaa..acaaa\
            aaaaa..aaaaa\
            .aaa....aaa.\
            ............\
            ............",
        stepping: None,
        variants: &[&[93, 98, 92], &[99, 100, 92], &[96, 101, 92], &[97, 102, 92], &[103, 104, 92], &[105, 106, 92]],
    },
    Accessory {
        name: "round glasses",
        over: Over::Glasses,
        picture: b"\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            .aaa....aaa.\
            abaaaccabaaa\
            aaaaa..aaaaa\
            .aaa....aaa.\
            ............\
            ............",
        stepping: None,
        variants: &[&[107, 92, 91], &[108, 92, 91], &[109, 92, 91], &[91, 92, 91], &[110, 92, 91], &[111, 92, 91]],
    },
    Accessory {
        name: "ski goggles",
        over: Over::Glasses,
        picture: b"\
            ............\
            ............\
            ............\
            ............\
            ............\
            ............\
            aaaaaaaaaaaa\
            abbccccdddda\
            abeccccdddda\
            .aaaa..aaaa.\
            ............\
            ............",
        stepping: None,
        variants: &[&[91, 29, 32, 45, 1], &[91, 4, 50, 29, 1], &[91, 45, 80, 52, 1], &[99, 29, 32, 45, 1], &[99, 4, 50, 29, 1], &[99, 45, 80, 52, 1]],
    },
    Accessory {
        name: "patch",
        over: Over::EyePatch,
        picture: b"\
            ............\
            ............\
            ............\
            aa..........\
            ..aa........\
            ....aa.....a\
            ..b...aaaaa.\
            ..cd..aaaaa.\
            .......aaa..\
            ............\
            ............\
            ............",
        stepping: None,
        variants: &[&[91, 112, 113, 113], &[91, 113, 113, 112]],
    },
];

/// The one that covers all but the eyes.
pub(crate) const NINJA: usize = 2;

/// The most colours one picture can have.
pub(crate) const MAX_COLOURS: usize = 14;

/// The colours of accessories.
pub(crate) static TRACKS: [Track; 144] = [
    Track {
        colours: &[0x1b1726],
        pairs: b"",
    },
    Track {
        colours: &[0xffffff],
        pairs: b"",
    },
    Track {
        colours: &[0x8da2c8],
        pairs: b"",
    },
    Track {
        colours: &[0xff3b3b],
        pairs: b"",
    },
    Track {
        colours: &[0x2fa8ff],
        pairs: b"",
    },
    Track {
        colours: &[0x5a3538, 0x532528, 0x4b2728, 0x362426, 0x2d1f25, 0x50371b, 0x2b3123, 0x1c2a2f, 0x1c3335, 0x17333c, 0x202c57, 0x252f5c, 0x1c1c31, 0x1f253e, 0x312354, 0x281d3a, 0x50223a, 0x1f1d2b, 0x562943, 0x3a1d30, 0x412146, 0x23224a, 0x1b384a, 0x24382d, 0x2c2c3b, 0x461e39, 0x192635, 0x4a4e62, 0x5a4b5a, 0x4a5357, 0x514b62, 0x5a4d52, 0x5a514a, 0x48535c, 0x5a4b35, 0x5a3f53, 0x5a492f, 0x4c4462],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0x2f62d6, 0x2fb887, 0x8b6bf0, 0xf0588e, 0xff9a2e, 0xe5492f],
        pairs: b"0000001000011101122130022224422245555455555555555554225445444555445224110004444211111111441545555552222444411114224514401425224",
    },
    Track {
        colours: &[0x2fb887, 0x8b6bf0, 0x2f62d6, 0xff9a2e, 0xf0588e, 0xe5492f],
        pairs: b"0000102001022202220300142224155353111531133333333334551551555300551555220004414522222223002353333135455555522224554325502551004",
    },
    Track {
        colours: &[0x8b6bf0, 0x2fb887, 0x2f62d6, 0xff9a2e, 0xe5492f, 0xf0588e],
        pairs: b"0000100001000000012230123134533450333503355555555154313553051133153135000034454100033002223555055353423555500334134505100511224",
    },
    Track {
        colours: &[0x284798, 0x287f65, 0x634da9, 0xa54169, 0xaf6c2b, 0x9e372b],
        pairs: b"0000001000011101122130022224422245555455555555555554225445444555445224110004444211111111441545555552222444411114224514401425224",
    },
    Track {
        colours: &[0x287f65, 0x634da9, 0x284798, 0xaf6c2b, 0xa54169, 0x9e372b],
        pairs: b"0000102001022202220300142224155353111531133333333334551551555300551555220004414522222223002353333135455555522224554325502551004",
    },
    Track {
        colours: &[0x634da9, 0x287f65, 0x284798, 0xaf6c2b, 0x9e372b, 0xa54169],
        pairs: b"0000100001000000012230123134533450333503355555555154313553051133153135000034454100033002223555055353423555500334134505100511224",
    },
    Track {
        colours: &[0xffc83d, 0xffffff],
        pairs: b"0000000000000000000000000001100010000100000000000001000110111000110001000001111000000000110010000000000111100001001001100100001",
    },
    Track {
        colours: &[0xffc83d, 0xffffff],
        pairs: b"0000000000000000000100000000000101000010011111111110000000000100000000000000000000000001000101111010000000000000000100000000000",
    },
    Track {
        colours: &[0xffc83d, 0xffffff],
        pairs: b"0000000000000000000010001010011000111001100000000000101001000011001010000010000000011000001000000101001000000110010000000000000",
    },
    Track {
        colours: &[0x7bd88f, 0xffc83d],
        pairs: b"0000000000011111111110011111111111111111111111111111111111111111111111000001111100011111111111111111111111111111111000000000000",
    },
    Track {
        colours: &[0x3e9e5c, 0xe09a12],
        pairs: b"0000000000011111111110011111111111111111111111111111111111111111111111000001111100011111111111111111111111111111111000000000000",
    },
    Track {
        colours: &[0xff9ec0, 0xffc83d],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000111110000011100000000000000000000000000000000111111101001",
    },
    Track {
        colours: &[0xd65a8a, 0xe09a12],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000111110000011100000000000000000000000000000000111111101001",
    },
    Track {
        colours: &[0xffffff, 0xff9ec0],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111100100001",
    },
    Track {
        colours: &[0xc9d2e3, 0xd65a8a],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111100100001",
    },
    Track {
        colours: &[0x294da4, 0x298a6b, 0x6b53b7, 0xb44570, 0xbf752b, 0xac3b2c],
        pairs: b"0000001000011101122130022224422245555455555555555554225445444555445224110004444211111111441545555552222444411114224514401425224",
    },
    Track {
        colours: &[0x298a6b, 0x6b53b7, 0x294da4, 0xbf752b, 0xb44570, 0xac3b2c],
        pairs: b"0000102001022202220300142224155353111531133333333334551551555300551555220004414522222223002353333135455555522224554325502551004",
    },
    Track {
        colours: &[0x6b53b7, 0x298a6b, 0x294da4, 0xbf752b, 0xac3b2c, 0xb44570],
        pairs: b"0000100001000000012230123134533450333503355555555154313553051133153135000034454100033002223555055353423555500334134505100511224",
    },
    Track {
        colours: &[0x8ca8e8, 0x8cd7bd, 0xbfadf6, 0xf6a3c0, 0xffc78c, 0xf09a8c],
        pairs: b"0000001000011101122130022224422245555455555555555554225445444555445224110004444211111111441545555552222444411114224514401425224",
    },
    Track {
        colours: &[0x8cd7bd, 0xbfadf6, 0x8ca8e8, 0xffc78c, 0xf6a3c0, 0xf09a8c],
        pairs: b"0000102001022202220300142224155353111531133333333334551551555300551555220004414522222223002353333135455555522224554325502551004",
    },
    Track {
        colours: &[0xbfadf6, 0x8cd7bd, 0x8ca8e8, 0xffc78c, 0xf09a8c, 0xf6a3c0],
        pairs: b"0000100001000000012230123134533450333503355555555154313553051133153135000034454100033002223555055353423555500334134505100511224",
    },
    Track {
        colours: &[0xff8468, 0xe5492f, 0xc9522f, 0x7e4828, 0x5e3524, 0xd98a00, 0x55751c, 0x1f5b49, 0x1f7d5c, 0x0f7c78, 0x2f62d6, 0x3f6fe8, 0x212c4f, 0x2c4a7c, 0x6c44cc, 0x4c2f70, 0xdb3f6e, 0x2b2f3a, 0xf0588e, 0x8c2f4b, 0xa63d9b, 0x3b3fa8, 0x1b8fa8, 0x3e8e41, 0x5a6472, 0xb8336a, 0x14505c, 0xc3ddff, 0xffd3e0, 0xc4f0d6, 0xded3ff, 0xffdac6, 0xffe9a8, 0xbdefea, 0xffe6a6, 0xffa6c9, 0xffe299, 0xcdbbff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0xffc83d],
        pairs: b"",
    },
    Track {
        colours: &[0xff7eb0],
        pairs: b"",
    },
    Track {
        colours: &[0x3f8cff],
        pairs: b"",
    },
    Track {
        colours: &[0x2fb887],
        pairs: b"",
    },
    Track {
        colours: &[0xff9a2e],
        pairs: b"",
    },
    Track {
        colours: &[0xe09a12],
        pairs: b"",
    },
    Track {
        colours: &[0xff8468, 0xe5492f, 0xc9522f, 0x7e4828, 0x5e3524, 0xd98a00, 0x55751c, 0x1f5b49, 0x1f7d5c, 0x0f7c78, 0x2f62d6, 0x3f6fe8, 0x212c4f, 0x2c4a7c, 0x6c44cc, 0x4c2f70, 0xdb3f6e, 0x2b2f3a, 0xf0588e, 0x8c2f4b, 0xa63d9b, 0x3b3fa8, 0x1b8fa8, 0x3e8e41, 0x5a6472, 0xb8336a, 0x14505c, 0xc3ddff, 0xffe6ed, 0xc4f0d6, 0xded3ff, 0xffeadf, 0xfff2cf, 0xbdefea, 0xffd25e, 0xffcee1, 0xffcb47, 0xcdbbff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0xff9ec0],
        pairs: b"",
    },
    Track {
        colours: &[0xff8468, 0xe5492f, 0xc9522f, 0x7e4828, 0x5e3524, 0xd98a00, 0x55751c, 0x1f5b49, 0x1f7d5c, 0x0f7c78, 0x2f62d6, 0x3f6fe8, 0x212c4f, 0x2c4a7c, 0x6c44cc, 0x4c2f70, 0xdb3f6e, 0x2b2f3a, 0xf0588e, 0x8c2f4b, 0xa63d9b, 0x3b3fa8, 0x1b8fa8, 0x3e8e41, 0x5a6472, 0xb8336a, 0x14505c, 0xdeecff, 0xffd3e0, 0xc4f0d6, 0xece6ff, 0xffdac6, 0xffe9a8, 0xbdefea, 0xffd25e, 0xffa6c9, 0xffcb47, 0xe3d9ff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0x7fd3ff],
        pairs: b"",
    },
    Track {
        colours: &[0xff8468, 0xe5492f, 0xc9522f, 0xb89a88, 0x5e3524, 0xd98a00, 0xa1b382, 0x83a49a, 0x1f7d5c, 0x0f7c78, 0x8ca8e8, 0x3f6fe8, 0x212c4f, 0x8a9bb6, 0xae98e2, 0x4c2f70, 0xdb3f6e, 0x2b2f3a, 0xf0588e, 0xbf8c9c, 0xce94c8, 0x9395cf, 0x1b8fa8, 0x3e8e41, 0xa4a9b1, 0xd78ead, 0x7d9ea5, 0xc3ddff, 0xffd3e0, 0xc4f0d6, 0xded3ff, 0xffdac6, 0xffe9a8, 0xbdefea, 0xffd25e, 0xffa6c9, 0xffcb47, 0xcdbbff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0x5b3fd6],
        pairs: b"",
    },
    Track {
        colours: &[0xff8468, 0xe5492f, 0xc9522f, 0x7e4828, 0xa68f86, 0xd98a00, 0x55751c, 0x83a49a, 0x1f7d5c, 0x0f7c78, 0x2f62d6, 0x3f6fe8, 0x848a9e, 0x8a9bb6, 0x6c44cc, 0x9c8cb0, 0xdb3f6e, 0x8a8c92, 0xf0588e, 0xbf8c9c, 0xa63d9b, 0x9395cf, 0x1b8fa8, 0x3e8e41, 0x5a6472, 0xb8336a, 0x7d9ea5, 0xc3ddff, 0xffd3e0, 0xc4f0d6, 0xded3ff, 0xffdac6, 0xffe9a8, 0xbdefea, 0xffd25e, 0xffa6c9, 0xffcb47, 0xcdbbff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0x27315f],
        pairs: b"",
    },
    Track {
        colours: &[0xff8468, 0xe5492f, 0xc9522f, 0xb89a88, 0xa68f86, 0xd98a00, 0x55751c, 0x83a49a, 0x1f7d5c, 0x0f7c78, 0x2f62d6, 0x3f6fe8, 0x212c4f, 0x8a9bb6, 0xae98e2, 0x9c8cb0, 0xdb3f6e, 0x2b2f3a, 0xf0588e, 0xbf8c9c, 0xa63d9b, 0x9395cf, 0x1b8fa8, 0x3e8e41, 0xa4a9b1, 0xb8336a, 0x7d9ea5, 0xc3ddff, 0xffd3e0, 0xc4f0d6, 0xded3ff, 0xffdac6, 0xffe9a8, 0xbdefea, 0xffd25e, 0xffa6c9, 0xffcb47, 0xcdbbff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0x8e2f5c],
        pairs: b"",
    },
    Track {
        colours: &[0xf2542d],
        pairs: b"",
    },
    Track {
        colours: &[0xffd84d],
        pairs: b"",
    },
    Track {
        colours: &[0x2f7bff],
        pairs: b"",
    },
    Track {
        colours: &[0xff8468, 0xe5492f, 0xc9522f, 0x7e4828, 0x5e3524, 0xd98a00, 0x55751c, 0x1f5b49, 0x1f7d5c, 0x0f7c78, 0x2f62d6, 0x3f6fe8, 0x212c4f, 0x2c4a7c, 0x6c44cc, 0x4c2f70, 0xdb3f6e, 0x2b2f3a, 0xf0588e, 0x8c2f4b, 0xa63d9b, 0x3b3fa8, 0x1b8fa8, 0x94c096, 0x5a6472, 0xb8336a, 0x14505c, 0xc3ddff, 0xffd3e0, 0xc4f0d6, 0xded3ff, 0xffdac6, 0xffe9a8, 0xbdefea, 0xffd25e, 0xffa6c9, 0xffcb47, 0xcdbbff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0x6cc24a],
        pairs: b"",
    },
    Track {
        colours: &[0x3f8f34],
        pairs: b"",
    },
    Track {
        colours: &[0x8b6bf0],
        pairs: b"",
    },
    Track {
        colours: &[0xff8468, 0xf09a8c, 0xe19f8c, 0x7e4828, 0x5e3524, 0xd98a00, 0x55751c, 0x1f5b49, 0x1f7d5c, 0x0f7c78, 0x2f62d6, 0x3f6fe8, 0x212c4f, 0x2c4a7c, 0x6c44cc, 0x4c2f70, 0xeb95af, 0x2b2f3a, 0xf0588e, 0x8c2f4b, 0xa63d9b, 0x3b3fa8, 0x1b8fa8, 0x3e8e41, 0x5a6472, 0xd78ead, 0x14505c, 0xc3ddff, 0xffd3e0, 0xc4f0d6, 0xded3ff, 0xffdac6, 0xffe9a8, 0xbdefea, 0xffd25e, 0xffa6c9, 0xffcb47, 0xcdbbff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0xe5383b],
        pairs: b"",
    },
    Track {
        colours: &[0x8d97ab],
        pairs: b"",
    },
    Track {
        colours: &[0xff8468, 0xf09a8c, 0xe19f8c, 0xb89a88, 0xa68f86, 0xd98a00, 0x55751c, 0x1f5b49, 0x1f7d5c, 0x0f7c78, 0x2f62d6, 0x3f6fe8, 0x212c4f, 0x2c4a7c, 0x6c44cc, 0x4c2f70, 0xdb3f6e, 0x2b2f3a, 0xf0588e, 0xbf8c9c, 0xa63d9b, 0x3b3fa8, 0x1b8fa8, 0x3e8e41, 0x5a6472, 0xb8336a, 0x14505c, 0xc3ddff, 0xffd3e0, 0xc4f0d6, 0xded3ff, 0xffdac6, 0xffe9a8, 0xbdefea, 0xffd25e, 0xffa6c9, 0xffcb47, 0xcdbbff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0x9a5b2e],
        pairs: b"",
    },
    Track {
        colours: &[0x6e3d1c],
        pairs: b"",
    },
    Track {
        colours: &[0xff8468, 0xe5492f, 0xc9522f, 0x7e4828, 0xa68f86, 0xd98a00, 0x55751c, 0x83a49a, 0x1f7d5c, 0x0f7c78, 0x2f62d6, 0x3f6fe8, 0x848a9e, 0x8a9bb6, 0x6c44cc, 0x9c8cb0, 0xdb3f6e, 0x8a8c92, 0xf0588e, 0xbf8c9c, 0xa63d9b, 0x3b3fa8, 0x1b8fa8, 0x94c096, 0x5a6472, 0xb8336a, 0x7d9ea5, 0xc3ddff, 0xffd3e0, 0xc4f0d6, 0xded3ff, 0xffdac6, 0xffe9a8, 0xbdefea, 0xffd25e, 0xffa6c9, 0xffcb47, 0xcdbbff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0x3a3340],
        pairs: b"",
    },
    Track {
        colours: &[0xc9d2e3],
        pairs: b"",
    },
    Track {
        colours: &[0xff8468, 0xe5492f, 0xc9522f, 0x7e4828, 0xa68f86, 0xd98a00, 0x55751c, 0x83a49a, 0x1f7d5c, 0x0f7c78, 0x2f62d6, 0x3f6fe8, 0x848a9e, 0x2c4a7c, 0x6c44cc, 0x4c2f70, 0xdb3f6e, 0x8a8c92, 0xf0588e, 0x8c2f4b, 0xa63d9b, 0x3b3fa8, 0x1b8fa8, 0x3e8e41, 0x5a6472, 0xb8336a, 0x14505c, 0xc3ddff, 0xffd3e0, 0xc4f0d6, 0xded3ff, 0xffdac6, 0xffe9a8, 0xbdefea, 0xffd25e, 0xffa6c9, 0xffcb47, 0xcdbbff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0xff8468, 0xe5492f, 0xc9522f, 0x7e4828, 0x5e3524, 0xd98a00, 0x55751c, 0x1f5b49, 0x1f7d5c, 0x0f7c78, 0x2f62d6, 0x3f6fe8, 0x212c4f, 0x2c4a7c, 0x6c44cc, 0x4c2f70, 0xdb3f6e, 0x2b2f3a, 0xf0588e, 0x8c2f4b, 0xa63d9b, 0x3b3fa8, 0x1b8fa8, 0x3e8e41, 0x5a6472, 0xb8336a, 0x14505c, 0xc3ddff, 0xffd3e0, 0xdef6e8, 0xded3ff, 0xffdac6, 0xffe9a8, 0xbdefea, 0xffd25e, 0xffcee1, 0xffcb47, 0xe3d9ff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0xa9b4c6],
        pairs: b"",
    },
    Track {
        colours: &[0x4a5368],
        pairs: b"",
    },
    Track {
        colours: &[0xe6ecf5],
        pairs: b"",
    },
    Track {
        colours: &[0x6f7b91],
        pairs: b"",
    },
    Track {
        colours: &[0xff9c94],
        pairs: b"",
    },
    Track {
        colours: &[0xa81f2b],
        pairs: b"",
    },
    Track {
        colours: &[0xff8468, 0xe5492f, 0xc9522f, 0x7e4828, 0x5e3524, 0xd98a00, 0x55751c, 0x1f5b49, 0x1f7d5c, 0x0f7c78, 0x8ca8e8, 0x95aff2, 0x212c4f, 0x2c4a7c, 0x6c44cc, 0x4c2f70, 0xdb3f6e, 0x2b2f3a, 0xf0588e, 0x8c2f4b, 0xa63d9b, 0x3b3fa8, 0x1b8fa8, 0x3e8e41, 0x5a6472, 0xb8336a, 0x14505c, 0xc3ddff, 0xffd3e0, 0xc4f0d6, 0xded3ff, 0xffdac6, 0xffe9a8, 0xbdefea, 0xffd25e, 0xffa6c9, 0xffcb47, 0xcdbbff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0xa9ccff],
        pairs: b"",
    },
    Track {
        colours: &[0x1c4fb0],
        pairs: b"",
    },
    Track {
        colours: &[0xffbbab, 0xf09a8c, 0xe19f8c, 0x7e4828, 0x5e3524, 0xeabe72, 0x55751c, 0x1f5b49, 0x1f7d5c, 0x0f7c78, 0x2f62d6, 0x3f6fe8, 0x212c4f, 0x2c4a7c, 0x6c44cc, 0x4c2f70, 0xeb95af, 0x2b2f3a, 0xf0588e, 0x8c2f4b, 0xa63d9b, 0x3b3fa8, 0x1b8fa8, 0x3e8e41, 0x5a6472, 0xb8336a, 0x14505c, 0xc3ddff, 0xffd3e0, 0xc4f0d6, 0xded3ff, 0xffdac6, 0xffe9a8, 0xbdefea, 0xffd25e, 0xffa6c9, 0xffcb47, 0xcdbbff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0xd9703f],
        pairs: b"",
    },
    Track {
        colours: &[0xf4a070],
        pairs: b"",
    },
    Track {
        colours: &[0xa84e28],
        pairs: b"",
    },
    Track {
        colours: &[0xff8468, 0xe5492f, 0xc9522f, 0x7e4828, 0x5e3524, 0xd98a00, 0x55751c, 0x1f5b49, 0x1f7d5c, 0x0f7c78, 0x2f62d6, 0x3f6fe8, 0x212c4f, 0x2c4a7c, 0x6c44cc, 0x4c2f70, 0xdb3f6e, 0x2b2f3a, 0xf0588e, 0x8c2f4b, 0xa63d9b, 0x3b3fa8, 0x1b8fa8, 0x3e8e41, 0x5a6472, 0xb8336a, 0x14505c, 0xdeecff, 0xffe6ed, 0xc4f0d6, 0xece6ff, 0xffeadf, 0xfff2cf, 0xdaf6f3, 0xffd25e, 0xffa6c9, 0xffcb47, 0xcdbbff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0xffe08a],
        pairs: b"",
    },
    Track {
        colours: &[0xffc21f],
        pairs: b"",
    },
    Track {
        colours: &[0x0e0b15],
        pairs: b"",
    },
    Track {
        colours: &[0xffbbab, 0xf09a8c, 0xc9522f, 0x7e4828, 0x5e3524, 0xeabe72, 0x55751c, 0x1f5b49, 0x1f7d5c, 0x0f7c78, 0x2f62d6, 0x3f6fe8, 0x212c4f, 0x2c4a7c, 0x6c44cc, 0x4c2f70, 0xdb3f6e, 0x2b2f3a, 0xf0588e, 0x8c2f4b, 0xa63d9b, 0x3b3fa8, 0x1b8fa8, 0x3e8e41, 0x5a6472, 0xb8336a, 0x14505c, 0xc3ddff, 0xffd3e0, 0xc4f0d6, 0xded3ff, 0xffdac6, 0xffe9a8, 0xbdefea, 0xffd25e, 0xffa6c9, 0xffcb47, 0xcdbbff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0xff7a1a],
        pairs: b"",
    },
    Track {
        colours: &[0xd95b05],
        pairs: b"",
    },
    Track {
        colours: &[0xffbbab, 0xe5492f, 0xc9522f, 0x7e4828, 0x5e3524, 0xd98a00, 0x55751c, 0x1f5b49, 0x1f7d5c, 0x0f7c78, 0x2f62d6, 0x3f6fe8, 0x212c4f, 0x2c4a7c, 0x6c44cc, 0x4c2f70, 0xdb3f6e, 0x2b2f3a, 0xf0588e, 0x8c2f4b, 0xa63d9b, 0x3b3fa8, 0x1b8fa8, 0x3e8e41, 0x5a6472, 0xb8336a, 0x14505c, 0xc3ddff, 0xffd3e0, 0xc4f0d6, 0xded3ff, 0xffdac6, 0xffe9a8, 0xbdefea, 0xffe6a6, 0xffa6c9, 0xffe299, 0xcdbbff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0xd9731a],
        pairs: b"",
    },
    Track {
        colours: &[0xff9a3d],
        pairs: b"",
    },
    Track {
        colours: &[0xff8468, 0xe5492f, 0xc9522f, 0xb89a88, 0xa68f86, 0xd98a00, 0x55751c, 0x83a49a, 0x83b7a5, 0x0f7c78, 0x2f62d6, 0x3f6fe8, 0x848a9e, 0x8a9bb6, 0x6c44cc, 0x9c8cb0, 0xdb3f6e, 0x8a8c92, 0xf0588e, 0xbf8c9c, 0xa63d9b, 0x9395cf, 0x1b8fa8, 0x94c096, 0xa4a9b1, 0xb8336a, 0x7d9ea5, 0xc3ddff, 0xffd3e0, 0xc4f0d6, 0xded3ff, 0xffdac6, 0xffe9a8, 0xbdefea, 0xffd25e, 0xffa6c9, 0xffcb47, 0xcdbbff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0x332e40],
        pairs: b"",
    },
    Track {
        colours: &[0x4a4458],
        pairs: b"",
    },
    Track {
        colours: &[0xff8468, 0xe5492f, 0xc9522f, 0x7e4828, 0x5e3524, 0xd98a00, 0x55751c, 0x1f5b49, 0x1f7d5c, 0x0f7c78, 0x2f62d6, 0x3f6fe8, 0x212c4f, 0x2c4a7c, 0x6c44cc, 0x4c2f70, 0xdb3f6e, 0x2b2f3a, 0xf0588e, 0x8c2f4b, 0xa63d9b, 0x3b3fa8, 0x1b8fa8, 0x3e8e41, 0x5a6472, 0xb8336a, 0x14505c, 0xdeecff, 0xffe6ed, 0xdef6e8, 0xece6ff, 0xffeadf, 0xfff2cf, 0xdaf6f3, 0xffd25e, 0xffa6c9, 0xffcb47, 0xcdbbff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
    },
    Track {
        colours: &[0xd8d2c4],
        pairs: b"",
    },
    Track {
        colours: &[0xf4f1ea],
        pairs: b"",
    },
    Track {
        colours: &[0x1b1726, 0xbfbec2],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0xffffff, 0x1b1726],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x6b3f22, 0xd5c9c1],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x1c2f6b, 0xbfc4d5],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0xb3202c, 0xe9c0c3],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x1f5b49, 0xc0d1cc],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x4c2f70, 0xccc4d6],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x432822, 0xcac2c1],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x27315f, 0xc2c5d2],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x1e2143, 0xc0c0ca],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x1a3837, 0xbec7c7],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x32204c, 0xc5c0cc],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x2b2f3a, 0xc3c4c7],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x20202f, 0xc0c0c4],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0xa63a1e, 0xe6c7c0],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x64261f, 0xd3c2c0],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x2f62d6, 0xc4d3f3],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x1f7d5c, 0xc0dad1],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x6c44cc, 0xd5caf0],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x0f7c78, 0xbbdad9],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0xa81f2b, 0xe6c0c3],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0xfff3e4, 0xffe9a8, 0xffdac6, 0xffd3e0, 0xffc9a3, 0xc4f0d6, 0xc3ddff, 0xe6f4b4, 0xa8e6c4, 0xbdefea, 0xded3ff, 0x2f62d6, 0xdb3f6e, 0x1f7d5c, 0x6c44cc, 0xc9522f, 0x7e4828, 0x0f7c78, 0x212c4f, 0x4c2f70, 0x2b2f3a],
        pairs: b"0102130214502143241560107128012750713901256012:06136213:6405:0135:3429301265:09403130213:01:63190137012605320:98419;<=>?@ABCBDD",
    },
    Track {
        colours: &[0x472731, 0x411a24, 0x3b1c24, 0x2b1a23, 0x241622, 0x3f291a, 0x222420, 0x161e2a, 0x16262e, 0x122634, 0x192049, 0x1d234d, 0x16142b, 0x191b35, 0x271947, 0x201533, 0x3f1832, 0x191527, 0x441e39, 0x2e152b, 0x34183c, 0x1c183f, 0x152a3f, 0x1d2a28, 0x232033, 0x381631, 0x141c2e, 0xc3ddff, 0xffd3e0, 0xc4f0d6, 0xded3ff, 0xffdac6, 0xffe9a8, 0xbdefea, 0xffd25e, 0xffa6c9, 0xff8468, 0xffcb47, 0xcdbbff],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRSTUV",
    },
    Track {
        colours: &[0x2f9bff, 0xa9dcff],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0xa9dcff, 0xffffff],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x1b6fe0, 0xa9dcff, 0x2f9bff],
        pairs: b"0011111111122222222221111112222211111111111111111112222222222222222222111112222211122222222222211111111222222222222222222220020",
    },
    Track {
        colours: &[0xa9dcff, 0xffffff],
        pairs: b"0011111111100000000001111110000011111111111111111110000000000000000000111110000011100000000000011111111000000000000000000000000",
    },
    Track {
        colours: &[0xf0408a, 0xfac9de],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x7a4de0, 0xd9cdf6],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x2f7bff, 0xc4daff],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0xe5383b, 0xf7c7c8],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0xd81b1b, 0xf4bfbf],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x1f5fe0, 0xc0d2f6],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0x14803c, 0xbddbc8],
        pairs: b"0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000111111111111",
    },
    Track {
        colours: &[0xe23b3b, 0xa82432, 0x6b0f1e, 0xff8a7a],
        pairs: b"0011111111100000000000022220000011111111112222211110000000000000000000111110000011100002222000011111111000022220000222323200000",
    },
    Track {
        colours: &[0xa82432, 0x6b0f1e, 0xe23b3b],
        pairs: b"0011111111100000000000000000000011111111110000011110000000000000000000111110000011100000000000011111111000000000000000202000000",
    },
    Track {
        colours: &[0x2c6be0, 0x1c489e, 0x13265e, 0x5aa9ff],
        pairs: b"0011111111100000000000011110000011111111111111111110000000001111100000111110000000000001111000011111111111111110000222223200000",
    },
    Track {
        colours: &[0x1c489e, 0x13265e, 0x2c6be0],
        pairs: b"0011111111100000000000011110000011111111111111111110000000001111100000111110000000000001111000011111111111111110000000002000000",
    },
    Track {
        colours: &[0x1f8a5b, 0x14603f, 0x0a3a26, 0x4fd08a],
        pairs: b"0011111111100000000000011110000011111111111111111110000000000000000000111110000011100001111000011111111000022220000222323200000",
    },
    Track {
        colours: &[0x14603f, 0x0a3a26, 0x1f8a5b],
        pairs: b"0011111111100000000000011110000011111111111111111110000000000000000000111110000011100001111000011111111000000000000000202000000",
    },
    Track {
        colours: &[0x7a45d6, 0x54289e, 0x33135f, 0xa27bf0],
        pairs: b"0000001111122222000000011110000011111111111111111110000000001111100000000000000000000001111000000000000111111110000212213203000",
    },
    Track {
        colours: &[0x54289e, 0x33135f, 0x7a45d6],
        pairs: b"0000001111100000000000011110000011111111111111111110000000001111100000000000000000000001111000000000000111111110000010012002000",
    },
    Track {
        colours: &[0xee5a8a, 0xb73462, 0x701a3c, 0xff8fbd],
        pairs: b"0011110000000000000001100000000000000000000000000000000000000000000000222220000011100000000000011111111000000000000322320200000",
    },
    Track {
        colours: &[0xb73462, 0x701a3c, 0xee5a8a],
        pairs: b"0011110000000000000001100000000000000000000000000000000000000000000000000000000011100000000000011111111000000000000200200000000",
    },
    Track {
        colours: &[0xffe9d6],
        pairs: b"",
    },
    Track {
        colours: &[0xffd23f],
        pairs: b"",
    },
    Track {
        colours: &[0xf5f0dc],
        pairs: b"",
    },
    Track {
        colours: &[0xffb3d0],
        pairs: b"",
    },
    Track {
        colours: &[0xfff0f4],
        pairs: b"",
    },
    Track {
        colours: &[0x5b2bb0, 0xffc93c, 0xff6fa8, 0xc9f7dc, 0xbdebff, 0xf0453a],
        pairs: b"0011111111122222222223311112222211111111111111111112222222222222222222111112222244422221111222211111111222211112222555555550050",
    },
    Track {
        colours: &[0x1c3f9e, 0xffc2dc, 0x4fd08a, 0xffc93c, 0x5b2bb0, 0x35b7f1, 0xc9f7dc],
        pairs: b"0011112222233333333334455553333355555555555555522223333333333333333333111113333366633335555333311111111333355553333444444440040",
    },
    Track {
        colours: &[0x0f5a3c, 0xbdebff, 0xffc2dc, 0x35b7f1, 0x1c3f9e, 0x4fd08a, 0x5b2bb0],
        pairs: b"0011112222233333333334455553333355555555555555522223333333333333333333111113333366633335555333311111111333355553333444444440040",
    },
    Track {
        colours: &[0x8a1230, 0xc9f7dc, 0xbdebff, 0x4fd08a, 0x0f5a3c, 0xffc2dc, 0x1c3f9e],
        pairs: b"0011112222233333333334455553333355555555555555522223333333333333333333111113333366633335555333311111111333355553333444444440040",
    },
];

/// The dyes for hair.
pub(crate) static DYES: [u32; 9] = [0xffffff, 0xffc83d, 0xff7eb0, 0x7fd3ff, 0x7be0a8, 0xb79bff, 0xe5383b, 0x2f62d6, 0x6c44cc];

/// The dyes of each colour pair, as positions in that list. There are four, and one more if the first is white.
pub(crate) static DYE_OF: [&[usize]; 127] = [
    &[3, 4, 7, 8], &[0, 3, 5, 7, 8], &[3, 5, 7, 8], &[0, 3, 5, 7, 8], &[0, 3, 5, 7, 8], &[0, 4, 5, 7, 8],
    &[3, 5, 7, 8], &[0, 3, 5, 7, 8], &[0, 3, 5, 7, 8], &[0, 3, 5, 7, 8], &[0, 1, 5, 7, 8], &[2, 5, 7, 8],
    &[0, 2, 5, 7, 8], &[0, 2, 3, 5, 7], &[0, 3, 5, 7, 8], &[0, 2, 4, 5, 7], &[0, 2, 5, 6, 7], &[0, 5, 6, 7, 8],
    &[0, 2, 3, 5, 7], &[0, 2, 5, 6, 7], &[0, 1, 2, 6, 7], &[3, 5, 7, 8], &[0, 3, 5, 7, 8], &[2, 5, 7, 8],
    &[2, 5, 7, 8], &[0, 2, 5, 7, 8], &[0, 2, 5, 7, 8], &[0, 2, 5, 6, 8], &[2, 5, 6, 8], &[0, 2, 3, 5, 6],
    &[0, 2, 5, 6, 8], &[2, 3, 5, 6], &[0, 2, 5, 6, 8], &[2, 5, 6, 8], &[2, 5, 6, 8], &[0, 2, 3, 5, 6],
    &[0, 4, 5, 6, 8], &[0, 1, 2, 5, 6], &[2, 3, 5, 6], &[0, 2, 3, 5, 6], &[0, 2, 3, 5, 6], &[0, 2, 5, 6, 8],
    &[0, 1, 2, 5, 6], &[2, 3, 4, 6], &[0, 2, 3, 5, 6], &[0, 2, 3, 5, 6], &[0, 1, 2, 4, 6], &[2, 3, 4, 6],
    &[0, 1, 2, 4, 6], &[0, 2, 3, 4, 6], &[0, 1, 2, 4, 6], &[0, 1, 2, 6, 7], &[0, 2, 5, 6, 7], &[0, 2, 3, 5, 6],
    &[0, 4, 5, 6, 7], &[0, 1, 2, 6, 7], &[0, 1, 2, 5, 6], &[0, 2, 3, 5, 6], &[2, 3, 5, 6], &[0, 1, 2, 5, 6],
    &[0, 1, 2, 4, 6], &[2, 3, 4, 6], &[0, 2, 3, 5, 6], &[0, 2, 4, 5, 6], &[0, 1, 2, 5, 6], &[0, 1, 2, 4, 6],
    &[0, 2, 4, 5, 6], &[0, 2, 3, 5, 6], &[0, 2, 3, 5, 6], &[0, 1, 2, 5, 6], &[0, 4, 5, 7, 8], &[3, 4, 7, 8],
    &[0, 3, 5, 7, 8], &[0, 3, 5, 7, 8], &[0, 1, 5, 7, 8], &[0, 2, 5, 6, 7], &[0, 1, 6, 7, 8], &[2, 5, 6, 7],
    &[0, 2, 5, 6, 7], &[0, 5, 6, 7, 8], &[3, 4, 7, 8], &[0, 1, 4, 7, 8], &[0, 3, 4, 7, 8], &[0, 2, 4, 5, 7],
    &[2, 3, 5, 7], &[0, 2, 3, 5, 7], &[0, 2, 3, 5, 7], &[0, 1, 2, 4, 5], &[0, 1, 2, 4, 5], &[1, 3, 4, 5],
    &[0, 2, 3, 4, 5], &[0, 1, 2, 4, 6], &[0, 1, 2, 5, 6], &[0, 2, 4, 5, 6], &[0, 2, 3, 5, 6], &[0, 1, 2, 5, 6],
    &[1, 2, 4, 6], &[0, 2, 3, 5, 6], &[0, 1, 2, 4, 6], &[2, 5, 6, 8], &[2, 5, 6, 8], &[0, 2, 5, 6, 8],
    &[0, 2, 5, 6, 8], &[0, 1, 2, 5, 6], &[2, 3, 4, 5], &[0, 1, 2, 5, 6], &[0, 2, 4, 5, 6], &[0, 3, 4, 5, 7],
    &[3, 4, 5, 7], &[0, 1, 2, 4, 7], &[0, 1, 2, 5, 7], &[0, 2, 5, 6, 8], &[0, 2, 3, 5, 6], &[0, 2, 3, 5, 6],
    &[0, 1, 2, 5, 6], &[1, 2, 5, 6], &[4, 5, 7, 8], &[2, 6, 7, 8], &[1, 2, 4, 6], &[2, 5, 7, 8],
    &[5, 6, 7, 8], &[2, 6, 7, 8], &[5, 6, 7, 8], &[0, 4, 6, 7, 8], &[0, 3, 4, 7, 8], &[5, 6, 7, 8],
    &[1, 6, 7, 8],
];

/// How hair is dyed, and how many patterns there are for each haircut.
pub(crate) static DYED: [(&str, usize); 4] = [("dyed stripe", 45), ("dyed patch", 10), ("dyed half", 2), ("dyed tips", 1)];

/// Tape in the hair: its name, its picture on the left side, and the haircuts it goes with.
pub(crate) static TAPES: [Tape; 4] = [
    Tape {
        name: "two strips of tape",
        colours: 2,
        picture: &[b"", b".AAAA", b"", b".BBBB"],
        haircuts: &[
            b"665555555566", b"666554455666", b"666655544445", b"766555555667", b"566556655665", b"456666666654",
            b"666655554444", b"555555333333", b"666666444444", b"666654456666", b"666555444333", b"656565656565",
            b"766655556667", b"665566556655", b"655566665556", b"666555443334", b"555666666555", b"665555665555",
            b"566655556665", b"455566665554", b"665566665566", b"456665566654", b"666655443322", b"455664455664",
            b"466554466554", b"456654456654", b"555555552255", b"666666663366", b"666654322222",
        ],
    },
    Tape {
        name: "tape in three colours",
        colours: 3,
        picture: &[b"", b".AAA", b".BBB", b".CCC"],
        haircuts: &[
            b"665555555566", b"666554455666", b"555544433334", b"666655544445", b"766555555667", b"666543345666",
            b"665544556655", b"566556655665", b"456666666654", b"555544443333", b"666655554444", b"555555333333",
            b"666666444444", b"555543345555", b"666654456666", b"666555444333", b"656565656565", b"655544445556",
            b"766655556667", b"665544444444", b"665566556655", b"655566665556", b"666555443334", b"765544445567",
            b"555666666555", b"665544445566", b"665555665555", b"455544445554", b"566655556665", b"455566665554",
            b"665566665566", b"666544566654", b"456665566654", b"556644446655", b"666655443322", b"666644444222",
            b"666533333333", b"455664455664", b"466554466554", b"456654456654", b"555555552255", b"666666663366",
            b"356543222222", b"555525552555", b"666636663666", b"666654322222",
        ],
    },
    Tape {
        name: "taped lock",
        colours: 2,
        picture: &[b"", b"", b"AAA", b"", b"BBB"],
        haircuts: &[
            b"666554455666", b"666655544445", b"766555555667", b"666543345666", b"666655554444", b"666666444444",
            b"666654456666", b"666555444333", b"766655556667", b"666555443334", b"666544566654", b"666655443322",
            b"666644444222", b"666533333333", b"666666663366", b"666636663666", b"666366636666", b"666654322222",
        ],
    },
    Tape {
        name: "little bits of tape",
        colours: 4,
        picture: &[b"", b".AA....CC", b"", b"....BB...DD"],
        haircuts: &[
            b"665555555566", b"766555555667", b"566556655665", b"456666666654", b"444455556666", b"656565656565",
            b"766655556667", b"665566556655", b"655566665556", b"555666666555", b"665555665555", b"566655556665",
            b"455566665554", b"665566665566", b"456665566654", b"663366666666", b"666366636666",
        ],
    },
];

/// The four colours that tape can have. They are here twice, to start at any of them.
pub(crate) static TAPE_TRACKS: [usize; 8] = [140, 141, 142, 143, 140, 141, 142, 143];

/// Tears, stickers and mufflers.
pub(crate) static MARKS: [Mark; 15] = [
    Mark {
        name: "crying a river",
        eyes: 4,
        hair: false,
        column: 1,
        follows: 1,
        row: 0,
        lowest: 9,
        highest: 0,
        sides: &[0, 1, 2],
        picture: &[b"AA", b"BA", b"AA", b"AB", b"AA", b"BA", b"AA", b"AB"],
        looks: &[
            [0, 0, 0, 1], [0, 0, 0, 2], [0, 0, 0, 3], [0, 0, 0, 4], [0, 1, 0, 1], [0, 1, 0, 3],
            [0, 1, 0, 4], [0, 2, 0, 1], [0, 2, 0, 3], [0, 2, 0, 4], [1, 0, 0, 1], [1, 0, 0, 2],
            [1, 0, 0, 3], [1, 0, 0, 4], [1, 1, 0, 1], [1, 1, 0, 3], [1, 1, 0, 4], [1, 2, 0, 1],
            [1, 2, 0, 3], [1, 2, 0, 4], [2, 0, 0, 1], [2, 0, 0, 2], [2, 0, 0, 3], [2, 0, 0, 4],
            [2, 1, 0, 1], [2, 1, 0, 3], [2, 1, 0, 4], [2, 2, 0, 1], [2, 2, 0, 3], [2, 2, 0, 4],
            [3, 0, 0, 1], [3, 0, 0, 2], [3, 0, 0, 3], [3, 0, 0, 4], [3, 1, 0, 1], [3, 1, 0, 3],
            [3, 1, 0, 4],
        ],
        variants: &[&[114, 115]],
    },
    Mark {
        name: "laughing tears",
        eyes: 4,
        hair: false,
        column: 0,
        follows: 0,
        row: -1,
        lowest: 8,
        highest: 0,
        sides: &[0, 1, 2],
        picture: &[b"A", b"BA", b"AA"],
        looks: &[
            [0, 0, 0, 1], [0, 0, 0, 2], [0, 0, 0, 3], [0, 0, 0, 4], [0, 1, 0, 1], [0, 1, 0, 3],
            [0, 1, 0, 4], [0, 2, 0, 1], [0, 2, 0, 3], [0, 2, 0, 4], [3, 0, 0, 1], [3, 0, 0, 2],
            [3, 0, 0, 3], [3, 0, 0, 4], [3, 1, 0, 1], [3, 1, 0, 3], [3, 1, 0, 4], [6, 0, 0, 1],
            [6, 0, 0, 3], [6, 0, 0, 4], [0, 0, 0, 5], [0, 0, 0, 6], [0, 1, 0, 5], [0, 1, 0, 6],
            [3, 0, 0, 5], [3, 0, 0, 6], [3, 1, 0, 5], [3, 1, 0, 6], [6, 0, 0, 5], [6, 0, 0, 6],
        ],
        variants: &[&[114, 115]],
    },
    Mark {
        name: "trickle",
        eyes: 4,
        hair: false,
        column: 1,
        follows: 2,
        row: 0,
        lowest: 9,
        highest: 0,
        sides: &[1, 2],
        picture: &[b"A", b"B", b"A", b"A", b"B", b"A", b"A", b"B"],
        looks: &[
            [0, 0, 0, 1], [0, 0, 0, 2], [0, 0, 0, 3], [0, 0, 0, 4], [0, 1, 0, 1], [0, 1, 0, 3],
            [0, 1, 0, 4], [0, 2, 0, 1], [0, 2, 0, 3], [0, 2, 0, 4], [1, 0, 0, 1], [1, 0, 0, 2],
            [1, 0, 0, 3], [1, 0, 0, 4], [1, 1, 0, 1], [1, 1, 0, 3], [1, 1, 0, 4], [2, 0, 0, 1],
            [2, 0, 0, 2], [2, 0, 0, 3], [2, 0, 0, 4], [2, 1, 0, 1], [2, 1, 0, 3], [2, 1, 0, 4],
            [3, 0, 0, 1], [3, 0, 0, 2], [3, 0, 0, 3], [3, 0, 0, 4], [3, 1, 0, 1], [3, 1, 0, 3],
            [3, 1, 0, 4],
        ],
        variants: &[&[114, 115]],
    },
    Mark {
        name: "big tear",
        eyes: 4,
        hair: false,
        column: 0,
        follows: 2,
        row: 0,
        lowest: 8,
        highest: 0,
        sides: &[1, 2],
        picture: &[b".A", b"AA", b"BA"],
        looks: &[
            [0, 0, 0, 1], [0, 0, 0, 2], [0, 0, 0, 3], [0, 0, 0, 4], [0, 1, 0, 1], [0, 1, 0, 3],
            [0, 1, 0, 4], [0, 2, 0, 1], [0, 2, 0, 3], [0, 2, 0, 4], [2, 0, 0, 1], [2, 0, 0, 2],
            [2, 0, 0, 3], [2, 0, 0, 4], [2, 1, 0, 1], [2, 1, 0, 3], [2, 1, 0, 4],
        ],
        variants: &[&[114, 115]],
    },
    Mark {
        name: "sweat drop",
        eyes: 4,
        hair: true,
        column: 1,
        follows: 0,
        row: 0,
        lowest: 0,
        highest: 0,
        sides: &[2],
        picture: &[b".A", b"AAA", b"AAB"],
        looks: &[
            [0, 0, 0, 1], [0, 0, 0, 2], [0, 0, 0, 3], [0, 0, 0, 4], [0, 0, 1, 0], [0, 0, 1, 1],
            [0, 0, 1, 2], [0, 0, 1, 3], [0, 0, 1, 4], [0, 1, 0, 1], [0, 1, 0, 3], [0, 1, 0, 4],
            [0, 1, 1, 0], [0, 1, 1, 1], [0, 1, 1, 3], [0, 1, 1, 4], [0, 2, 0, 1], [0, 2, 0, 3],
            [0, 2, 0, 4], [0, 2, 1, 0], [0, 2, 1, 1], [0, 2, 1, 3], [0, 2, 1, 4], [1, 0, 0, 1],
            [1, 0, 0, 2], [1, 0, 0, 3], [1, 0, 0, 4], [1, 0, 1, 0], [1, 0, 1, 1], [1, 0, 1, 2],
            [1, 0, 1, 3], [1, 0, 1, 4], [1, 1, 0, 1], [1, 1, 0, 3], [1, 1, 0, 4], [1, 1, 1, 0],
            [1, 1, 1, 1], [1, 1, 1, 3], [1, 1, 1, 4], [1, 2, 0, 1], [1, 2, 0, 3], [1, 2, 0, 4],
            [1, 2, 1, 0], [1, 2, 1, 1], [1, 2, 1, 3], [1, 2, 1, 4], [2, 0, 0, 1], [2, 0, 0, 2],
            [2, 0, 0, 3], [2, 0, 0, 4], [2, 0, 1, 0], [2, 0, 1, 1], [2, 0, 1, 2], [2, 0, 1, 3],
            [2, 0, 1, 4], [2, 1, 0, 1], [2, 1, 0, 3], [2, 1, 0, 4], [2, 1, 1, 0], [2, 1, 1, 1],
            [2, 1, 1, 3], [2, 1, 1, 4], [2, 2, 0, 1], [2, 2, 0, 3], [2, 2, 0, 4], [2, 2, 1, 0],
            [2, 2, 1, 1], [2, 2, 1, 3], [2, 2, 1, 4], [3, 0, 0, 1], [3, 0, 0, 2], [3, 0, 0, 3],
            [3, 0, 0, 4], [3, 0, 1, 0], [3, 0, 1, 1], [3, 0, 1, 2], [3, 0, 1, 3], [3, 0, 1, 4],
            [3, 1, 0, 1], [3, 1, 0, 3], [3, 1, 0, 4], [3, 1, 1, 0], [3, 1, 1, 1], [3, 1, 1, 3],
            [3, 1, 1, 4],
        ],
        variants: &[&[116, 117]],
    },
    Mark {
        name: "flower sticker",
        eyes: 5,
        hair: false,
        column: 1,
        follows: 0,
        row: 1,
        lowest: 9,
        highest: 0,
        sides: &[1, 2],
        picture: &[b".A", b"ABA", b".A"],
        looks: &[
            [0, 0, 0, 1], [0, 0, 0, 2], [0, 0, 0, 3], [0, 0, 0, 4], [0, 1, 0, 1], [0, 1, 0, 3],
            [0, 1, 0, 4], [0, 2, 0, 1], [0, 2, 0, 3], [0, 2, 0, 4], [1, 0, 0, 1], [1, 0, 0, 2],
            [1, 0, 0, 3], [1, 0, 0, 4], [1, 1, 0, 1], [1, 1, 0, 3], [1, 1, 0, 4], [1, 2, 0, 1],
            [1, 2, 0, 3], [1, 2, 0, 4], [2, 0, 0, 1], [2, 0, 0, 2], [2, 0, 0, 3], [2, 0, 0, 4],
            [2, 1, 0, 1], [2, 1, 0, 3], [2, 1, 0, 4], [2, 2, 0, 1], [2, 2, 0, 3], [2, 2, 0, 4],
            [3, 0, 0, 1], [3, 0, 0, 2], [3, 0, 0, 3], [3, 0, 0, 4], [3, 1, 0, 1], [3, 1, 0, 3],
            [3, 1, 0, 4], [6, 0, 0, 1], [6, 0, 0, 3], [6, 0, 0, 4],
        ],
        variants: &[&[118, 45], &[119, 45], &[120, 1]],
    },
    Mark {
        name: "heart sticker",
        eyes: 5,
        hair: false,
        column: 1,
        follows: 0,
        row: 1,
        lowest: 9,
        highest: 0,
        sides: &[1, 2],
        picture: &[b"A.A", b"AAA", b".A"],
        looks: &[
            [0, 0, 0, 1], [0, 0, 0, 2], [0, 0, 0, 3], [0, 0, 0, 4], [0, 1, 0, 1], [0, 1, 0, 3],
            [0, 1, 0, 4], [0, 2, 0, 1], [0, 2, 0, 3], [0, 2, 0, 4], [1, 0, 0, 1], [1, 0, 0, 2],
            [1, 0, 0, 3], [1, 0, 0, 4], [1, 1, 0, 1], [1, 1, 0, 3], [1, 1, 0, 4], [1, 2, 0, 1],
            [1, 2, 0, 3], [1, 2, 0, 4], [2, 0, 0, 1], [2, 0, 0, 2], [2, 0, 0, 3], [2, 0, 0, 4],
            [2, 1, 0, 1], [2, 1, 0, 3], [2, 1, 0, 4], [2, 2, 0, 1], [2, 2, 0, 3], [2, 2, 0, 4],
            [3, 0, 0, 1], [3, 0, 0, 2], [3, 0, 0, 3], [3, 0, 0, 4], [3, 1, 0, 1], [3, 1, 0, 3],
            [3, 1, 0, 4], [6, 0, 0, 1], [6, 0, 0, 3], [6, 0, 0, 4],
        ],
        variants: &[&[121], &[118], &[119]],
    },
    Mark {
        name: "face paint",
        eyes: 5,
        hair: false,
        column: 1,
        follows: 1,
        row: 1,
        lowest: 10,
        highest: 0,
        sides: &[0],
        picture: &[b"AA"],
        looks: &[
            [1, 0, 0, 1], [1, 0, 0, 2], [1, 0, 0, 3], [1, 0, 0, 4], [2, 0, 0, 1], [2, 0, 0, 2],
            [2, 0, 0, 3], [2, 0, 0, 4], [3, 0, 0, 1], [3, 0, 0, 2], [3, 0, 0, 3], [3, 0, 0, 4],
        ],
        variants: &[&[122], &[123], &[124]],
    },
    Mark {
        name: "knitted muffler",
        eyes: 6,
        hair: false,
        column: 0,
        follows: 0,
        row: 2,
        lowest: 10,
        highest: 9,
        sides: &[1],
        picture: &[b"AAABAAABAAAB", b"AABAAABAAABA", b"ABAAABAAABAA"],
        looks: &[
            [0, 0, 0, 1], [0, 0, 1, 0], [0, 0, 1, 1], [0, 1, 0, 1], [0, 1, 1, 0], [0, 1, 1, 1],
            [0, 2, 0, 1], [0, 2, 1, 0], [0, 2, 1, 1], [2, 0, 0, 1], [2, 0, 1, 0], [2, 0, 1, 1],
            [2, 1, 0, 1], [2, 1, 1, 0], [2, 1, 1, 1], [2, 2, 0, 1], [2, 2, 1, 0], [2, 2, 1, 1],
        ],
        variants: &[&[125, 126], &[127, 128], &[129, 130], &[131, 132], &[133, 134]],
    },
    Mark {
        name: "knitted muffler",
        eyes: 6,
        hair: true,
        column: 0,
        follows: 0,
        row: 2,
        lowest: 10,
        highest: 9,
        sides: &[1],
        picture: &[b"AAABAAABAAAB", b"AABAAABAAABA", b"ABAAABAAABAA"],
        looks: &[
            [1, 0, 0, 1], [1, 0, 1, 0], [1, 0, 1, 1], [1, 1, 0, 1], [1, 1, 1, 0], [1, 1, 1, 1],
            [1, 2, 0, 1], [1, 2, 1, 0], [1, 2, 1, 1], [3, 0, 0, 1], [3, 0, 1, 0], [3, 0, 1, 1],
            [3, 1, 0, 1], [3, 1, 1, 0], [3, 1, 1, 1], [6, 0, 0, 1], [6, 0, 1, 1], [4, 1, 0, 1],
            [4, 1, 1, 1], [4, 2, 0, 1], [4, 2, 1, 1], [5, 1, 0, 1], [5, 1, 1, 1], [5, 2, 0, 1],
            [5, 2, 1, 1],
        ],
        variants: &[&[125, 126], &[127, 128], &[129, 130], &[131, 132], &[133, 134]],
    },
    Mark {
        name: "knitted muffler",
        eyes: 6,
        hair: true,
        column: 0,
        follows: 0,
        row: 3,
        lowest: 10,
        highest: 9,
        sides: &[1],
        picture: &[b"AAABAAABAAAB", b"AABAAABAAABA", b"ABAAABAAABAA"],
        looks: &[
            [0, 0, 0, 2], [0, 0, 0, 3], [0, 0, 0, 4], [0, 0, 1, 2], [0, 0, 1, 3], [0, 0, 1, 4],
            [0, 1, 0, 3], [0, 1, 0, 4], [0, 1, 1, 3], [0, 1, 1, 4], [0, 2, 0, 3], [0, 2, 0, 4],
            [0, 2, 1, 3], [0, 2, 1, 4], [2, 0, 0, 2], [2, 0, 0, 3], [2, 0, 0, 4], [2, 0, 1, 2],
            [2, 0, 1, 3], [2, 0, 1, 4], [2, 1, 0, 3], [2, 1, 0, 4], [2, 1, 1, 3], [2, 1, 1, 4],
            [2, 2, 0, 3], [2, 2, 0, 4], [2, 2, 1, 3], [2, 2, 1, 4],
        ],
        variants: &[&[125, 126], &[127, 128], &[129, 130], &[131, 132], &[133, 134]],
    },
    Mark {
        name: "muffler up to the nose",
        eyes: 7,
        hair: false,
        column: 0,
        follows: 0,
        row: 1,
        lowest: 9,
        highest: 8,
        sides: &[1],
        picture: &[b"AAAAAAAAAAAA", b"AAAAAAAAAAAA", b"BBBBBBBBBBBB", b"AAAAAAAAAAAA"],
        looks: &[
            [0, 0, 0, 0], [0, 1, 0, 0], [0, 2, 0, 0], [2, 0, 0, 0], [2, 1, 0, 0], [2, 2, 0, 0],
        ],
        variants: &[&[125, 126], &[127, 128], &[129, 130], &[131, 132], &[133, 134]],
    },
    Mark {
        name: "muffler up to the nose",
        eyes: 7,
        hair: true,
        column: 0,
        follows: 0,
        row: 1,
        lowest: 9,
        highest: 8,
        sides: &[1],
        picture: &[b"AAAAAAAAAAAA", b"AAAAAAAAAAAA", b"BBBBBBBBBBBB", b"AAAAAAAAAAAA"],
        looks: &[
            [1, 0, 0, 0], [1, 1, 0, 0], [1, 2, 0, 0], [3, 0, 0, 0], [3, 1, 0, 0], [4, 1, 0, 0],
            [4, 2, 0, 0], [5, 1, 0, 0], [5, 2, 0, 0], [6, 0, 0, 0],
        ],
        variants: &[&[125, 126], &[127, 128], &[129, 130], &[131, 132], &[133, 134]],
    },
    Mark {
        name: "muffler with a hanging end",
        eyes: 8,
        hair: false,
        column: 0,
        follows: 0,
        row: 1,
        lowest: 9,
        highest: 8,
        sides: &[1, 2],
        picture: &[b"AAAAAAAAAAAA", b"BBBBBBBAAABB", b"AAAAAABAAABA", b"AAAAAABCCCBA"],
        looks: &[
            [0, 0, 0, 0], [0, 1, 0, 0], [0, 2, 0, 0], [2, 0, 0, 0], [2, 1, 0, 0], [2, 2, 0, 0],
        ],
        variants: &[&[125, 126, 135], &[127, 128, 136], &[129, 130, 137], &[131, 132, 138], &[133, 134, 139]],
    },
    Mark {
        name: "muffler with a hanging end",
        eyes: 8,
        hair: true,
        column: 0,
        follows: 0,
        row: 1,
        lowest: 9,
        highest: 8,
        sides: &[1, 2],
        picture: &[b"AAAAAAAAAAAA", b"BBBBBBBAAABB", b"AAAAAABAAABA", b"AAAAAABCCCBA"],
        looks: &[
            [1, 0, 0, 0], [1, 1, 0, 0], [1, 2, 0, 0], [3, 0, 0, 0], [3, 1, 0, 0], [4, 1, 0, 0],
            [4, 2, 0, 0], [5, 1, 0, 0], [5, 2, 0, 0], [6, 0, 0, 0],
        ],
        variants: &[&[125, 126, 135], &[127, 128, 136], &[129, 130, 137], &[131, 132, 138], &[133, 134, 139]],
    },
];

/// How many sets of designs there are.
pub(crate) const NEWEST_SET: u32 = 3;

/// The set for a call that does not ask for one. It stays the same until a new major version.
pub(crate) const DEFAULT_SET: u32 = 2;

/// How many different Peeks there are.
pub(crate) const COUNT: u32 = 870125260;

/// For each set, the chances of every pose, wear, head and eyes, out of 1,000.
pub(crate) static CHANCES: [[&[u32]; 4]; 3] = [
    [&[907, 45, 45, 3], &[845, 120, 35], &[840, 160], &[879, 100, 1, 20]],
    [&[907, 45, 45, 3], &[845, 120, 35], &[840, 120, 40], &[879, 100, 1, 20]],
    [&[908, 45, 45, 2], &[850, 120, 30], &[814, 120, 40, 26], &[835, 100, 1, 20, 11, 11, 11, 8, 3]],
];

/// A block is one drawing in a range of colour pairs. They are in the order of their numbers.
pub(crate) static BLOCKS: [Block; 656] = [
    Block { set: 1, parts: [0, 0, 0, 0], extra: Extra::Nothing, weight: 8, stars: 0, start: 0, faces: 11193, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 0, 0, 0], extra: Extra::CatMouth, weight: 2, stars: 0, start: 1421511, faces: 2988, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 0, 0, 1], extra: Extra::Nothing, weight: 8, stars: 1, start: 1800987, faces: 2952, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 0, 0, 2], extra: Extra::Nothing, weight: 8, stars: 5, start: 2175891, faces: 96, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 0, 0, 3], extra: Extra::Nothing, weight: 8, stars: 2, start: 2188083, faces: 332, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 0, 1, 0], extra: Extra::Nothing, weight: 8, stars: 1, start: 2230247, faces: 5334, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 0, 1, 1], extra: Extra::Nothing, weight: 8, stars: 2, start: 2907665, faces: 1008, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 0, 1, 3], extra: Extra::Nothing, weight: 8, stars: 3, start: 3035681, faces: 168, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(3), weight: 2, stars: 1, start: 3057017, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(4), weight: 2, stars: 1, start: 3347339, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(5), weight: 2, stars: 1, start: 3637661, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(6), weight: 2, stars: 1, start: 3927983, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(7), weight: 2, stars: 1, start: 4218305, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(8), weight: 2, stars: 1, start: 4508627, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(9), weight: 2, stars: 1, start: 4798949, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(10), weight: 2, stars: 1, start: 4895723, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(3), weight: 2, stars: 2, start: 5186045, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(4), weight: 2, stars: 2, start: 5240909, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(5), weight: 2, stars: 2, start: 5295773, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(6), weight: 2, stars: 2, start: 5350637, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(7), weight: 2, stars: 2, start: 5405501, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(8), weight: 2, stars: 2, start: 5460365, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(9), weight: 2, stars: 2, start: 5515229, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(10), weight: 2, stars: 2, start: 5533517, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 2], extra: Extra::Accessory(3), weight: 2, stars: 6, start: 5588381, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 2], extra: Extra::Accessory(4), weight: 2, stars: 6, start: 5590667, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 2], extra: Extra::Accessory(5), weight: 2, stars: 6, start: 5592953, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 2], extra: Extra::Accessory(6), weight: 2, stars: 6, start: 5595239, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 2], extra: Extra::Accessory(7), weight: 2, stars: 6, start: 5597525, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 2], extra: Extra::Accessory(8), weight: 2, stars: 6, start: 5599811, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 2], extra: Extra::Accessory(9), weight: 2, stars: 6, start: 5602097, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 2], extra: Extra::Accessory(10), weight: 2, stars: 6, start: 5602859, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 3], extra: Extra::Accessory(3), weight: 2, stars: 3, start: 5605145, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 3], extra: Extra::Accessory(4), weight: 2, stars: 3, start: 5614289, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 3], extra: Extra::Accessory(5), weight: 2, stars: 3, start: 5623433, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 3], extra: Extra::Accessory(6), weight: 2, stars: 3, start: 5632577, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 3], extra: Extra::Accessory(7), weight: 2, stars: 3, start: 5641721, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 3], extra: Extra::Accessory(8), weight: 2, stars: 3, start: 5650865, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 3], extra: Extra::Accessory(9), weight: 2, stars: 3, start: 5660009, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 3], extra: Extra::Accessory(10), weight: 2, stars: 3, start: 5663057, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(11), weight: 2, stars: 3, start: 5672201, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(12), weight: 2, stars: 3, start: 5962523, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(13), weight: 2, stars: 3, start: 6252845, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(14), weight: 2, stars: 3, start: 6349619, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(15), weight: 2, stars: 3, start: 6543167, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(16), weight: 2, stars: 3, start: 6639941, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(17), weight: 2, stars: 3, start: 6930263, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(18), weight: 2, stars: 3, start: 7027037, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(19), weight: 2, stars: 3, start: 7220585, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(20), weight: 2, stars: 3, start: 7510907, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(21), weight: 2, stars: 3, start: 7801229, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(22), weight: 1, stars: 3, start: 8091551, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(23), weight: 1, stars: 3, start: 8188325, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(0), weight: 2, stars: 3, start: 8285099, faces: 135, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(1), weight: 2, stars: 3, start: 8302244, faces: 135, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(11), weight: 2, stars: 4, start: 8319389, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(12), weight: 2, stars: 4, start: 8374253, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(13), weight: 2, stars: 4, start: 8429117, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(14), weight: 2, stars: 4, start: 8447405, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(15), weight: 2, stars: 4, start: 8483981, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(16), weight: 2, stars: 4, start: 8502269, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(17), weight: 2, stars: 4, start: 8557133, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(18), weight: 2, stars: 4, start: 8575421, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(19), weight: 2, stars: 4, start: 8611997, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(20), weight: 2, stars: 4, start: 8666861, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(21), weight: 2, stars: 4, start: 8721725, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(22), weight: 1, stars: 4, start: 8776589, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(23), weight: 1, stars: 4, start: 8794877, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(2), weight: 2, stars: 4, start: 8813165, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(11), weight: 2, stars: 8, start: 8814689, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(12), weight: 2, stars: 8, start: 8816975, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(13), weight: 2, stars: 8, start: 8819261, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(14), weight: 2, stars: 8, start: 8820023, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(15), weight: 2, stars: 8, start: 8821547, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(16), weight: 2, stars: 8, start: 8822309, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(17), weight: 2, stars: 8, start: 8824595, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(18), weight: 2, stars: 8, start: 8825357, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(19), weight: 2, stars: 8, start: 8826881, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(20), weight: 2, stars: 8, start: 8829167, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(21), weight: 2, stars: 8, start: 8831453, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(22), weight: 1, stars: 8, start: 8833739, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(23), weight: 1, stars: 8, start: 8834501, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 3], extra: Extra::Accessory(11), weight: 2, stars: 5, start: 8835263, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 3], extra: Extra::Accessory(12), weight: 2, stars: 5, start: 8844407, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 3], extra: Extra::Accessory(13), weight: 2, stars: 5, start: 8853551, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 3], extra: Extra::Accessory(14), weight: 2, stars: 5, start: 8856599, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 3], extra: Extra::Accessory(15), weight: 2, stars: 5, start: 8862695, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 3], extra: Extra::Accessory(16), weight: 2, stars: 5, start: 8865743, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 3], extra: Extra::Accessory(17), weight: 2, stars: 5, start: 8874887, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 3], extra: Extra::Accessory(18), weight: 2, stars: 5, start: 8877935, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 3], extra: Extra::Accessory(19), weight: 2, stars: 5, start: 8884031, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 3], extra: Extra::Accessory(20), weight: 2, stars: 5, start: 8893175, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 3], extra: Extra::Accessory(21), weight: 2, stars: 5, start: 8902319, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 3], extra: Extra::Accessory(22), weight: 1, stars: 5, start: 8911463, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 3], extra: Extra::Accessory(23), weight: 1, stars: 5, start: 8914511, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 1, 0], extra: Extra::Accessory(0), weight: 2, stars: 4, start: 8917559, faces: 126, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 1, 0], extra: Extra::Accessory(1), weight: 2, stars: 4, start: 8933561, faces: 126, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 0, 1, 0], extra: Extra::Nothing, weight: 8, stars: 2, start: 8949563, faces: 10668, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 0, 1, 1], extra: Extra::Nothing, weight: 8, stars: 3, start: 10304399, faces: 2016, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 0, 1, 3], extra: Extra::Nothing, weight: 8, stars: 4, start: 10560431, faces: 336, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 0], extra: Extra::Accessory(3), weight: 2, stars: 2, start: 10603103, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 0], extra: Extra::Accessory(4), weight: 2, stars: 2, start: 11183747, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 0], extra: Extra::Accessory(5), weight: 2, stars: 2, start: 11764391, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 0], extra: Extra::Accessory(6), weight: 2, stars: 2, start: 12345035, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 0], extra: Extra::Accessory(7), weight: 2, stars: 2, start: 12925679, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 0], extra: Extra::Accessory(8), weight: 2, stars: 2, start: 13506323, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 0], extra: Extra::Accessory(9), weight: 2, stars: 2, start: 14086967, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 0], extra: Extra::Accessory(10), weight: 2, stars: 2, start: 14280515, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 1], extra: Extra::Accessory(3), weight: 2, stars: 3, start: 14861159, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 1], extra: Extra::Accessory(4), weight: 2, stars: 3, start: 14970887, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 1], extra: Extra::Accessory(5), weight: 2, stars: 3, start: 15080615, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 1], extra: Extra::Accessory(6), weight: 2, stars: 3, start: 15190343, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 1], extra: Extra::Accessory(7), weight: 2, stars: 3, start: 15300071, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 1], extra: Extra::Accessory(8), weight: 2, stars: 3, start: 15409799, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 1], extra: Extra::Accessory(9), weight: 2, stars: 3, start: 15519527, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 1], extra: Extra::Accessory(10), weight: 2, stars: 3, start: 15556103, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 2], extra: Extra::Accessory(3), weight: 2, stars: 7, start: 15665831, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 2], extra: Extra::Accessory(4), weight: 2, stars: 7, start: 15670403, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 2], extra: Extra::Accessory(5), weight: 2, stars: 7, start: 15674975, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 2], extra: Extra::Accessory(6), weight: 2, stars: 7, start: 15679547, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 2], extra: Extra::Accessory(7), weight: 2, stars: 7, start: 15684119, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 2], extra: Extra::Accessory(8), weight: 2, stars: 7, start: 15688691, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 2], extra: Extra::Accessory(9), weight: 2, stars: 7, start: 15693263, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 2], extra: Extra::Accessory(10), weight: 2, stars: 7, start: 15694787, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 3], extra: Extra::Accessory(3), weight: 2, stars: 4, start: 15699359, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 3], extra: Extra::Accessory(4), weight: 2, stars: 4, start: 15717647, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 3], extra: Extra::Accessory(5), weight: 2, stars: 4, start: 15735935, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 3], extra: Extra::Accessory(6), weight: 2, stars: 4, start: 15754223, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 3], extra: Extra::Accessory(7), weight: 2, stars: 4, start: 15772511, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 3], extra: Extra::Accessory(8), weight: 2, stars: 4, start: 15790799, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 3], extra: Extra::Accessory(9), weight: 2, stars: 4, start: 15809087, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 3], extra: Extra::Accessory(10), weight: 2, stars: 4, start: 15815183, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(11), weight: 2, stars: 4, start: 15833471, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(12), weight: 2, stars: 4, start: 16414115, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(13), weight: 2, stars: 4, start: 16994759, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(14), weight: 2, stars: 4, start: 17188307, faces: 3048, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(15), weight: 2, stars: 4, start: 17575403, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(16), weight: 2, stars: 4, start: 17768951, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(17), weight: 2, stars: 4, start: 18349595, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(18), weight: 2, stars: 4, start: 18543143, faces: 3048, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(19), weight: 2, stars: 4, start: 18930239, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(20), weight: 2, stars: 4, start: 19510883, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(21), weight: 2, stars: 4, start: 20091527, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(22), weight: 1, stars: 4, start: 20672171, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(23), weight: 1, stars: 4, start: 20865719, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(0), weight: 2, stars: 4, start: 21059267, faces: 270, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(1), weight: 2, stars: 4, start: 21093557, faces: 270, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(11), weight: 2, stars: 5, start: 21127847, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(12), weight: 2, stars: 5, start: 21237575, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(13), weight: 2, stars: 5, start: 21347303, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(14), weight: 2, stars: 5, start: 21383879, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(15), weight: 2, stars: 5, start: 21457031, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(16), weight: 2, stars: 5, start: 21493607, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(17), weight: 2, stars: 5, start: 21603335, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(18), weight: 2, stars: 5, start: 21639911, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(19), weight: 2, stars: 5, start: 21713063, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(20), weight: 2, stars: 5, start: 21822791, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(21), weight: 2, stars: 5, start: 21932519, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(22), weight: 1, stars: 5, start: 22042247, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(23), weight: 1, stars: 5, start: 22078823, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(2), weight: 2, stars: 5, start: 22115399, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(11), weight: 2, stars: 9, start: 22118447, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(12), weight: 2, stars: 9, start: 22123019, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(13), weight: 2, stars: 9, start: 22127591, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(14), weight: 2, stars: 9, start: 22129115, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(15), weight: 2, stars: 9, start: 22132163, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(16), weight: 2, stars: 9, start: 22133687, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(17), weight: 2, stars: 9, start: 22138259, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(18), weight: 2, stars: 9, start: 22139783, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(19), weight: 2, stars: 9, start: 22142831, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(20), weight: 2, stars: 9, start: 22147403, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(21), weight: 2, stars: 9, start: 22151975, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(22), weight: 1, stars: 9, start: 22156547, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(23), weight: 1, stars: 9, start: 22158071, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 3], extra: Extra::Accessory(11), weight: 2, stars: 6, start: 22159595, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 3], extra: Extra::Accessory(12), weight: 2, stars: 6, start: 22177883, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 3], extra: Extra::Accessory(13), weight: 2, stars: 6, start: 22196171, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 3], extra: Extra::Accessory(14), weight: 2, stars: 6, start: 22202267, faces: 96, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 3], extra: Extra::Accessory(15), weight: 2, stars: 6, start: 22214459, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 3], extra: Extra::Accessory(16), weight: 2, stars: 6, start: 22220555, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 3], extra: Extra::Accessory(17), weight: 2, stars: 6, start: 22238843, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 3], extra: Extra::Accessory(18), weight: 2, stars: 6, start: 22244939, faces: 96, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 3], extra: Extra::Accessory(19), weight: 2, stars: 6, start: 22257131, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 3], extra: Extra::Accessory(20), weight: 2, stars: 6, start: 22275419, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 3], extra: Extra::Accessory(21), weight: 2, stars: 6, start: 22293707, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 3], extra: Extra::Accessory(22), weight: 1, stars: 6, start: 22311995, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 3], extra: Extra::Accessory(23), weight: 1, stars: 6, start: 22318091, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 1, 0], extra: Extra::Accessory(0), weight: 2, stars: 5, start: 22324187, faces: 252, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 1, 0], extra: Extra::Accessory(1), weight: 2, stars: 5, start: 22356191, faces: 252, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 0, 1, 0], extra: Extra::Nothing, weight: 8, stars: 2, start: 22388195, faces: 5334, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 0, 1, 1], extra: Extra::Nothing, weight: 8, stars: 3, start: 23065613, faces: 1008, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 0, 1, 3], extra: Extra::Nothing, weight: 8, stars: 4, start: 23193629, faces: 168, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 0], extra: Extra::Accessory(3), weight: 2, stars: 2, start: 23214965, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 0], extra: Extra::Accessory(4), weight: 2, stars: 2, start: 23505287, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 0], extra: Extra::Accessory(5), weight: 2, stars: 2, start: 23795609, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 0], extra: Extra::Accessory(6), weight: 2, stars: 2, start: 24085931, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 0], extra: Extra::Accessory(7), weight: 2, stars: 2, start: 24376253, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 0], extra: Extra::Accessory(8), weight: 2, stars: 2, start: 24666575, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 0], extra: Extra::Accessory(9), weight: 2, stars: 2, start: 24956897, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 0], extra: Extra::Accessory(10), weight: 2, stars: 2, start: 25053671, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 1], extra: Extra::Accessory(3), weight: 2, stars: 3, start: 25343993, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 1], extra: Extra::Accessory(4), weight: 2, stars: 3, start: 25398857, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 1], extra: Extra::Accessory(5), weight: 2, stars: 3, start: 25453721, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 1], extra: Extra::Accessory(6), weight: 2, stars: 3, start: 25508585, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 1], extra: Extra::Accessory(7), weight: 2, stars: 3, start: 25563449, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 1], extra: Extra::Accessory(8), weight: 2, stars: 3, start: 25618313, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 1], extra: Extra::Accessory(9), weight: 2, stars: 3, start: 25673177, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 1], extra: Extra::Accessory(10), weight: 2, stars: 3, start: 25691465, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 2], extra: Extra::Accessory(3), weight: 2, stars: 7, start: 25746329, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 2], extra: Extra::Accessory(4), weight: 2, stars: 7, start: 25748615, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 2], extra: Extra::Accessory(5), weight: 2, stars: 7, start: 25750901, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 2], extra: Extra::Accessory(6), weight: 2, stars: 7, start: 25753187, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 2], extra: Extra::Accessory(7), weight: 2, stars: 7, start: 25755473, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 2], extra: Extra::Accessory(8), weight: 2, stars: 7, start: 25757759, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 2], extra: Extra::Accessory(9), weight: 2, stars: 7, start: 25760045, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 2], extra: Extra::Accessory(10), weight: 2, stars: 7, start: 25760807, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 3], extra: Extra::Accessory(3), weight: 2, stars: 4, start: 25763093, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 3], extra: Extra::Accessory(4), weight: 2, stars: 4, start: 25772237, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 3], extra: Extra::Accessory(5), weight: 2, stars: 4, start: 25781381, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 3], extra: Extra::Accessory(6), weight: 2, stars: 4, start: 25790525, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 3], extra: Extra::Accessory(7), weight: 2, stars: 4, start: 25799669, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 3], extra: Extra::Accessory(8), weight: 2, stars: 4, start: 25808813, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 3], extra: Extra::Accessory(9), weight: 2, stars: 4, start: 25817957, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 3], extra: Extra::Accessory(10), weight: 2, stars: 4, start: 25821005, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(11), weight: 2, stars: 4, start: 25830149, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(12), weight: 2, stars: 4, start: 26120471, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(13), weight: 2, stars: 4, start: 26410793, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(14), weight: 2, stars: 4, start: 26507567, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(15), weight: 2, stars: 4, start: 26701115, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(16), weight: 2, stars: 4, start: 26797889, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(17), weight: 2, stars: 4, start: 27088211, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(18), weight: 2, stars: 4, start: 27184985, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(19), weight: 2, stars: 4, start: 27378533, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(20), weight: 2, stars: 4, start: 27668855, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(21), weight: 2, stars: 4, start: 27959177, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(22), weight: 1, stars: 4, start: 28249499, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(23), weight: 1, stars: 4, start: 28346273, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(0), weight: 2, stars: 4, start: 28443047, faces: 135, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(1), weight: 2, stars: 4, start: 28460192, faces: 135, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(11), weight: 2, stars: 5, start: 28477337, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(12), weight: 2, stars: 5, start: 28532201, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(13), weight: 2, stars: 5, start: 28587065, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(14), weight: 2, stars: 5, start: 28605353, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(15), weight: 2, stars: 5, start: 28641929, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(16), weight: 2, stars: 5, start: 28660217, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(17), weight: 2, stars: 5, start: 28715081, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(18), weight: 2, stars: 5, start: 28733369, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(19), weight: 2, stars: 5, start: 28769945, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(20), weight: 2, stars: 5, start: 28824809, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(21), weight: 2, stars: 5, start: 28879673, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(22), weight: 1, stars: 5, start: 28934537, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(23), weight: 1, stars: 5, start: 28952825, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(2), weight: 2, stars: 5, start: 28971113, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(11), weight: 2, stars: 9, start: 28972637, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(12), weight: 2, stars: 9, start: 28974923, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(13), weight: 2, stars: 9, start: 28977209, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(14), weight: 2, stars: 9, start: 28977971, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(15), weight: 2, stars: 9, start: 28979495, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(16), weight: 2, stars: 9, start: 28980257, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(17), weight: 2, stars: 9, start: 28982543, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(18), weight: 2, stars: 9, start: 28983305, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(19), weight: 2, stars: 9, start: 28984829, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(20), weight: 2, stars: 9, start: 28987115, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(21), weight: 2, stars: 9, start: 28989401, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(22), weight: 1, stars: 9, start: 28991687, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(23), weight: 1, stars: 9, start: 28992449, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 3], extra: Extra::Accessory(11), weight: 2, stars: 6, start: 28993211, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 3], extra: Extra::Accessory(12), weight: 2, stars: 6, start: 29002355, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 3], extra: Extra::Accessory(13), weight: 2, stars: 6, start: 29011499, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 3], extra: Extra::Accessory(14), weight: 2, stars: 6, start: 29014547, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 3], extra: Extra::Accessory(15), weight: 2, stars: 6, start: 29020643, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 3], extra: Extra::Accessory(16), weight: 2, stars: 6, start: 29023691, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 3], extra: Extra::Accessory(17), weight: 2, stars: 6, start: 29032835, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 3], extra: Extra::Accessory(18), weight: 2, stars: 6, start: 29035883, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 3], extra: Extra::Accessory(19), weight: 2, stars: 6, start: 29041979, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 3], extra: Extra::Accessory(20), weight: 2, stars: 6, start: 29051123, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 3], extra: Extra::Accessory(21), weight: 2, stars: 6, start: 29060267, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 3], extra: Extra::Accessory(22), weight: 1, stars: 6, start: 29069411, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 3], extra: Extra::Accessory(23), weight: 1, stars: 6, start: 29072459, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 1, 0], extra: Extra::Accessory(0), weight: 2, stars: 5, start: 29075507, faces: 126, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 1, 0], extra: Extra::Accessory(1), weight: 2, stars: 5, start: 29091509, faces: 126, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 0, 0, 0], extra: Extra::Nothing, weight: 2, stars: 5, start: 29107511, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 0, 0, 1], extra: Extra::Nothing, weight: 2, stars: 6, start: 29162375, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 0, 1, 0], extra: Extra::Nothing, weight: 2, stars: 6, start: 29198951, faces: 1008, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 0, 1, 1], extra: Extra::Nothing, weight: 2, stars: 7, start: 29326967, faces: 672, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 0], extra: Extra::Accessory(3), weight: 2, stars: 6, start: 29412311, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 0], extra: Extra::Accessory(4), weight: 2, stars: 6, start: 30006671, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 0], extra: Extra::Accessory(5), weight: 2, stars: 6, start: 30601031, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 0], extra: Extra::Accessory(6), weight: 2, stars: 6, start: 31195391, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 0], extra: Extra::Accessory(7), weight: 2, stars: 6, start: 31789751, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 0], extra: Extra::Accessory(8), weight: 2, stars: 6, start: 32384111, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 0], extra: Extra::Accessory(9), weight: 2, stars: 6, start: 32978471, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 0], extra: Extra::Accessory(10), weight: 2, stars: 6, start: 33176591, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 1], extra: Extra::Accessory(3), weight: 2, stars: 7, start: 33770951, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 1], extra: Extra::Accessory(4), weight: 2, stars: 7, start: 33990407, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 1], extra: Extra::Accessory(5), weight: 2, stars: 7, start: 34209863, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 1], extra: Extra::Accessory(6), weight: 2, stars: 7, start: 34429319, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 1], extra: Extra::Accessory(7), weight: 2, stars: 7, start: 34648775, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 1], extra: Extra::Accessory(8), weight: 2, stars: 7, start: 34868231, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 1], extra: Extra::Accessory(9), weight: 2, stars: 7, start: 35087687, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 1], extra: Extra::Accessory(10), weight: 2, stars: 7, start: 35160839, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(11), weight: 2, stars: 8, start: 35380295, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(12), weight: 2, stars: 8, start: 35974655, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(13), weight: 2, stars: 8, start: 36569015, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(14), weight: 2, stars: 8, start: 36767135, faces: 3120, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(15), weight: 2, stars: 8, start: 37163375, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(16), weight: 2, stars: 8, start: 37361495, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(17), weight: 2, stars: 8, start: 37955855, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(18), weight: 2, stars: 8, start: 38153975, faces: 3120, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(19), weight: 2, stars: 8, start: 38550215, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(20), weight: 2, stars: 8, start: 39144575, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(21), weight: 2, stars: 8, start: 39738935, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(22), weight: 1, stars: 8, start: 40333295, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(23), weight: 1, stars: 8, start: 40531415, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(0), weight: 2, stars: 8, start: 40729535, faces: 108, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(11), weight: 2, stars: 9, start: 40743251, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(12), weight: 2, stars: 9, start: 40962707, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(13), weight: 2, stars: 9, start: 41182163, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(14), weight: 2, stars: 9, start: 41255315, faces: 1152, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(15), weight: 2, stars: 9, start: 41401619, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(16), weight: 2, stars: 9, start: 41474771, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(17), weight: 2, stars: 9, start: 41694227, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(18), weight: 2, stars: 9, start: 41767379, faces: 1152, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(19), weight: 2, stars: 9, start: 41913683, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(20), weight: 2, stars: 9, start: 42133139, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(21), weight: 2, stars: 9, start: 42352595, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(22), weight: 1, stars: 9, start: 42572051, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(23), weight: 1, stars: 9, start: 42645203, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(2), weight: 2, stars: 9, start: 42718355, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 1, 0], extra: Extra::Accessory(0), weight: 2, stars: 9, start: 42724451, faces: 252, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 1, 0, 0], extra: Extra::Accessory(24), weight: 2, stars: 1, start: 42756455, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 1, 0, 0], extra: Extra::Accessory(25), weight: 2, stars: 1, start: 43046777, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 0], extra: Extra::Accessory(26), weight: 2, stars: 3, start: 43143551, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 0], extra: Extra::Accessory(27), weight: 2, stars: 3, start: 43433873, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 0], extra: Extra::Accessory(28), weight: 2, stars: 3, start: 43724195, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 0], extra: Extra::Accessory(29), weight: 2, stars: 3, start: 43820969, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 0], extra: Extra::Accessory(30), weight: 2, stars: 3, start: 44111291, faces: 810, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 0], extra: Extra::Accessory(31), weight: 2, stars: 3, start: 44214161, faces: 810, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 0], extra: Extra::Accessory(32), weight: 2, stars: 3, start: 44317031, faces: 810, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 0], extra: Extra::Accessory(33), weight: 2, stars: 3, start: 44419901, faces: 810, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 0], extra: Extra::Accessory(34), weight: 2, stars: 3, start: 44522771, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 1, 0], extra: Extra::Accessory(30), weight: 2, stars: 4, start: 44591351, faces: 756, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 1, 0], extra: Extra::Accessory(31), weight: 2, stars: 4, start: 44687363, faces: 756, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 1, 0], extra: Extra::Accessory(32), weight: 2, stars: 4, start: 44783375, faces: 756, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 1, 0], extra: Extra::Accessory(33), weight: 2, stars: 4, start: 44879387, faces: 756, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 1, 0], extra: Extra::Accessory(34), weight: 2, stars: 4, start: 44975399, faces: 504, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 1, 0, 1], extra: Extra::Accessory(24), weight: 2, stars: 2, start: 45039407, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 1, 0, 1], extra: Extra::Accessory(25), weight: 2, stars: 2, start: 45094271, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 1], extra: Extra::Accessory(26), weight: 2, stars: 4, start: 45112559, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 1], extra: Extra::Accessory(27), weight: 2, stars: 4, start: 45167423, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 1], extra: Extra::Accessory(28), weight: 2, stars: 4, start: 45222287, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 1], extra: Extra::Accessory(29), weight: 2, stars: 4, start: 45240575, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 1, 0, 2], extra: Extra::Accessory(24), weight: 2, stars: 6, start: 45295439, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 1, 0, 2], extra: Extra::Accessory(25), weight: 2, stars: 6, start: 45297725, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 2], extra: Extra::Accessory(26), weight: 2, stars: 8, start: 45298487, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 2], extra: Extra::Accessory(27), weight: 2, stars: 8, start: 45300773, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 2], extra: Extra::Accessory(28), weight: 2, stars: 8, start: 45303059, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 2], extra: Extra::Accessory(29), weight: 2, stars: 8, start: 45303821, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 1, 0, 3], extra: Extra::Accessory(24), weight: 2, stars: 3, start: 45306107, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 1, 0, 3], extra: Extra::Accessory(25), weight: 2, stars: 3, start: 45315251, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 3], extra: Extra::Accessory(26), weight: 2, stars: 5, start: 45318299, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 3], extra: Extra::Accessory(27), weight: 2, stars: 5, start: 45327443, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 3], extra: Extra::Accessory(28), weight: 2, stars: 5, start: 45336587, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 2, 0, 3], extra: Extra::Accessory(29), weight: 2, stars: 5, start: 45339635, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 1, 0, 0], extra: Extra::Accessory(24), weight: 2, stars: 2, start: 45348779, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 1, 0, 0], extra: Extra::Accessory(25), weight: 2, stars: 2, start: 45929423, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 0], extra: Extra::Accessory(26), weight: 2, stars: 4, start: 46122971, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 0], extra: Extra::Accessory(27), weight: 2, stars: 4, start: 46703615, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 0], extra: Extra::Accessory(28), weight: 2, stars: 4, start: 47284259, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 0], extra: Extra::Accessory(29), weight: 2, stars: 4, start: 47477807, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 0], extra: Extra::Accessory(30), weight: 2, stars: 4, start: 48058451, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 0], extra: Extra::Accessory(31), weight: 2, stars: 4, start: 48264191, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 0], extra: Extra::Accessory(32), weight: 2, stars: 4, start: 48469931, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 0], extra: Extra::Accessory(33), weight: 2, stars: 4, start: 48675671, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 0], extra: Extra::Accessory(34), weight: 2, stars: 4, start: 48881411, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 1, 0], extra: Extra::Accessory(30), weight: 2, stars: 5, start: 49018571, faces: 1512, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 1, 0], extra: Extra::Accessory(31), weight: 2, stars: 5, start: 49210595, faces: 1512, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 1, 0], extra: Extra::Accessory(32), weight: 2, stars: 5, start: 49402619, faces: 1512, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 1, 0], extra: Extra::Accessory(33), weight: 2, stars: 5, start: 49594643, faces: 1512, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 1, 0], extra: Extra::Accessory(34), weight: 2, stars: 5, start: 49786667, faces: 1008, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 1, 0, 1], extra: Extra::Accessory(24), weight: 2, stars: 3, start: 49914683, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 1, 0, 1], extra: Extra::Accessory(25), weight: 2, stars: 3, start: 50024411, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 1], extra: Extra::Accessory(26), weight: 2, stars: 5, start: 50060987, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 1], extra: Extra::Accessory(27), weight: 2, stars: 5, start: 50170715, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 1], extra: Extra::Accessory(28), weight: 2, stars: 5, start: 50280443, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 1], extra: Extra::Accessory(29), weight: 2, stars: 5, start: 50317019, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 1, 0, 2], extra: Extra::Accessory(24), weight: 2, stars: 7, start: 50426747, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 1, 0, 2], extra: Extra::Accessory(25), weight: 2, stars: 7, start: 50431319, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 2], extra: Extra::Accessory(26), weight: 2, stars: 9, start: 50432843, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 2], extra: Extra::Accessory(27), weight: 2, stars: 9, start: 50437415, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 2], extra: Extra::Accessory(28), weight: 2, stars: 9, start: 50441987, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 2], extra: Extra::Accessory(29), weight: 2, stars: 9, start: 50443511, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 1, 0, 3], extra: Extra::Accessory(24), weight: 2, stars: 4, start: 50448083, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 1, 0, 3], extra: Extra::Accessory(25), weight: 2, stars: 4, start: 50466371, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 3], extra: Extra::Accessory(26), weight: 2, stars: 6, start: 50472467, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 3], extra: Extra::Accessory(27), weight: 2, stars: 6, start: 50490755, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 3], extra: Extra::Accessory(28), weight: 2, stars: 6, start: 50509043, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [1, 2, 0, 3], extra: Extra::Accessory(29), weight: 2, stars: 6, start: 50515139, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 1, 0, 0], extra: Extra::Accessory(24), weight: 2, stars: 2, start: 50533427, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 1, 0, 0], extra: Extra::Accessory(25), weight: 2, stars: 2, start: 50823749, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 0], extra: Extra::Accessory(26), weight: 2, stars: 4, start: 50920523, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 0], extra: Extra::Accessory(27), weight: 2, stars: 4, start: 51210845, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 0], extra: Extra::Accessory(28), weight: 2, stars: 4, start: 51501167, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 0], extra: Extra::Accessory(29), weight: 2, stars: 4, start: 51597941, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 0], extra: Extra::Accessory(30), weight: 2, stars: 4, start: 51888263, faces: 810, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 0], extra: Extra::Accessory(31), weight: 2, stars: 4, start: 51991133, faces: 810, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 0], extra: Extra::Accessory(32), weight: 2, stars: 4, start: 52094003, faces: 810, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 0], extra: Extra::Accessory(33), weight: 2, stars: 4, start: 52196873, faces: 810, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 0], extra: Extra::Accessory(34), weight: 2, stars: 4, start: 52299743, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 1, 0], extra: Extra::Accessory(30), weight: 2, stars: 5, start: 52368323, faces: 756, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 1, 0], extra: Extra::Accessory(31), weight: 2, stars: 5, start: 52464335, faces: 756, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 1, 0], extra: Extra::Accessory(32), weight: 2, stars: 5, start: 52560347, faces: 756, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 1, 0], extra: Extra::Accessory(33), weight: 2, stars: 5, start: 52656359, faces: 756, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 1, 0], extra: Extra::Accessory(34), weight: 2, stars: 5, start: 52752371, faces: 504, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 1, 0, 1], extra: Extra::Accessory(24), weight: 2, stars: 3, start: 52816379, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 1, 0, 1], extra: Extra::Accessory(25), weight: 2, stars: 3, start: 52871243, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 1], extra: Extra::Accessory(26), weight: 2, stars: 5, start: 52889531, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 1], extra: Extra::Accessory(27), weight: 2, stars: 5, start: 52944395, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 1], extra: Extra::Accessory(28), weight: 2, stars: 5, start: 52999259, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 1], extra: Extra::Accessory(29), weight: 2, stars: 5, start: 53017547, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 1, 0, 2], extra: Extra::Accessory(24), weight: 2, stars: 7, start: 53072411, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 1, 0, 2], extra: Extra::Accessory(25), weight: 2, stars: 7, start: 53074697, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 2], extra: Extra::Accessory(26), weight: 2, stars: 9, start: 53075459, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 2], extra: Extra::Accessory(27), weight: 2, stars: 9, start: 53077745, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 2], extra: Extra::Accessory(28), weight: 2, stars: 9, start: 53080031, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 2], extra: Extra::Accessory(29), weight: 2, stars: 9, start: 53080793, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 1, 0, 3], extra: Extra::Accessory(24), weight: 2, stars: 4, start: 53083079, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 1, 0, 3], extra: Extra::Accessory(25), weight: 2, stars: 4, start: 53092223, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 3], extra: Extra::Accessory(26), weight: 2, stars: 6, start: 53095271, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 3], extra: Extra::Accessory(27), weight: 2, stars: 6, start: 53104415, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 3], extra: Extra::Accessory(28), weight: 2, stars: 6, start: 53113559, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [2, 2, 0, 3], extra: Extra::Accessory(29), weight: 2, stars: 6, start: 53116607, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [3, 1, 0, 0], extra: Extra::Accessory(24), weight: 2, stars: 6, start: 53125751, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [3, 1, 0, 0], extra: Extra::Accessory(25), weight: 2, stars: 6, start: 53720111, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [3, 2, 0, 0], extra: Extra::Accessory(26), weight: 2, stars: 8, start: 53918231, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [3, 2, 0, 0], extra: Extra::Accessory(27), weight: 2, stars: 8, start: 54512591, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [3, 2, 0, 0], extra: Extra::Accessory(28), weight: 2, stars: 8, start: 55106951, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [3, 2, 0, 0], extra: Extra::Accessory(29), weight: 2, stars: 8, start: 55305071, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [3, 1, 0, 1], extra: Extra::Accessory(24), weight: 2, stars: 7, start: 55899431, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [3, 1, 0, 1], extra: Extra::Accessory(25), weight: 2, stars: 7, start: 56118887, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [3, 2, 0, 1], extra: Extra::Accessory(26), weight: 2, stars: 9, start: 56192039, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [3, 2, 0, 1], extra: Extra::Accessory(27), weight: 2, stars: 9, start: 56411495, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [3, 2, 0, 1], extra: Extra::Accessory(28), weight: 2, stars: 9, start: 56630951, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [3, 2, 0, 1], extra: Extra::Accessory(29), weight: 2, stars: 9, start: 56704103, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 0, 2, 0], extra: Extra::Dyed(0), weight: 6, stars: 2, start: 56923559, faces: 1783080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 0, 2, 0], extra: Extra::Dyed(1), weight: 2, stars: 2, start: 283374719, faces: 396240, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 0, 2, 0], extra: Extra::Dyed(2), weight: 2, stars: 2, start: 333697199, faces: 79248, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 0, 2, 0], extra: Extra::Dyed(3), weight: 1, stars: 2, start: 343761695, faces: 39624, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 0, 2, 1], extra: Extra::Dyed(0), weight: 6, stars: 3, start: 348793943, faces: 336960, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 0, 2, 1], extra: Extra::Dyed(1), weight: 2, stars: 3, start: 391587863, faces: 74880, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 0, 2, 1], extra: Extra::Dyed(2), weight: 2, stars: 3, start: 401097623, faces: 14976, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 0, 2, 1], extra: Extra::Dyed(3), weight: 1, stars: 3, start: 402999575, faces: 7488, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 0, 2, 3], extra: Extra::Dyed(0), weight: 6, stars: 4, start: 403950551, faces: 56160, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 0, 2, 3], extra: Extra::Dyed(1), weight: 2, stars: 4, start: 411082871, faces: 12480, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 0, 2, 3], extra: Extra::Dyed(2), weight: 2, stars: 4, start: 412667831, faces: 2496, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 2, parts: [0, 0, 2, 3], extra: Extra::Dyed(3), weight: 1, stars: 4, start: 412984823, faces: 1248, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 0, 4], extra: Extra::Nothing, weight: 2, stars: 3, start: 413143319, faces: 29796, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 1, 4], extra: Extra::Nothing, weight: 2, stars: 4, start: 416927411, faces: 8316, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 4], extra: Extra::Dyed(0), weight: 6, stars: 5, start: 417983543, faces: 412560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 4], extra: Extra::Dyed(1), weight: 2, stars: 5, start: 470378663, faces: 91680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 4], extra: Extra::Dyed(2), weight: 2, stars: 5, start: 482022023, faces: 18336, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 4], extra: Extra::Dyed(3), weight: 1, stars: 5, start: 484350695, faces: 9168, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 4], extra: Extra::Accessory(3), weight: 2, stars: 4, start: 485515031, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 4], extra: Extra::Accessory(4), weight: 2, stars: 4, start: 486193973, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 4], extra: Extra::Accessory(5), weight: 2, stars: 4, start: 486872915, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 4], extra: Extra::Accessory(6), weight: 2, stars: 4, start: 487551857, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 4], extra: Extra::Accessory(7), weight: 2, stars: 4, start: 488230799, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 4], extra: Extra::Accessory(8), weight: 2, stars: 4, start: 488909741, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 4], extra: Extra::Accessory(9), weight: 2, stars: 4, start: 489588683, faces: 1782, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 4], extra: Extra::Accessory(10), weight: 2, stars: 4, start: 489814997, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 4], extra: Extra::Accessory(24), weight: 2, stars: 4, start: 490493939, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 4], extra: Extra::Accessory(25), weight: 2, stars: 4, start: 491172881, faces: 1782, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 4], extra: Extra::Accessory(11), weight: 2, stars: 6, start: 491399195, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 4], extra: Extra::Accessory(12), weight: 2, stars: 6, start: 492078137, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 4], extra: Extra::Accessory(13), weight: 2, stars: 6, start: 492757079, faces: 1782, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 4], extra: Extra::Accessory(14), weight: 2, stars: 6, start: 492983393, faces: 3564, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 4], extra: Extra::Accessory(15), weight: 2, stars: 6, start: 493436021, faces: 1782, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 4], extra: Extra::Accessory(16), weight: 2, stars: 6, start: 493662335, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 4], extra: Extra::Accessory(17), weight: 2, stars: 6, start: 494341277, faces: 1782, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 4], extra: Extra::Accessory(18), weight: 2, stars: 6, start: 494567591, faces: 3564, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 4], extra: Extra::Accessory(19), weight: 2, stars: 6, start: 495020219, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 4], extra: Extra::Accessory(20), weight: 2, stars: 6, start: 495699161, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 4], extra: Extra::Accessory(21), weight: 2, stars: 6, start: 496378103, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 4], extra: Extra::Accessory(22), weight: 1, stars: 6, start: 497057045, faces: 1782, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 4], extra: Extra::Accessory(23), weight: 1, stars: 6, start: 497283359, faces: 1782, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 4], extra: Extra::Accessory(26), weight: 2, stars: 6, start: 497509673, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 4], extra: Extra::Accessory(27), weight: 2, stars: 6, start: 498188615, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 4], extra: Extra::Accessory(28), weight: 2, stars: 6, start: 498867557, faces: 1782, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 4], extra: Extra::Accessory(29), weight: 2, stars: 6, start: 499093871, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 0, 5], extra: Extra::Nothing, weight: 2, stars: 3, start: 499772813, faces: 40248, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 1, 5], extra: Extra::Nothing, weight: 2, stars: 4, start: 504884309, faces: 14448, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 5], extra: Extra::Dyed(0), weight: 6, stars: 5, start: 506719205, faces: 557280, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 5], extra: Extra::Dyed(1), weight: 2, stars: 5, start: 577493765, faces: 123840, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 5], extra: Extra::Dyed(2), weight: 2, stars: 5, start: 593221445, faces: 24768, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 5], extra: Extra::Dyed(3), weight: 1, stars: 5, start: 596366981, faces: 12384, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 5], extra: Extra::Accessory(3), weight: 2, stars: 4, start: 597939749, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 5], extra: Extra::Accessory(4), weight: 2, stars: 4, start: 599119325, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 5], extra: Extra::Accessory(5), weight: 2, stars: 4, start: 600298901, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 5], extra: Extra::Accessory(6), weight: 2, stars: 4, start: 601478477, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 5], extra: Extra::Accessory(7), weight: 2, stars: 4, start: 602658053, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 5], extra: Extra::Accessory(8), weight: 2, stars: 4, start: 603837629, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 5], extra: Extra::Accessory(9), weight: 2, stars: 4, start: 605017205, faces: 3096, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 5], extra: Extra::Accessory(10), weight: 2, stars: 4, start: 605410397, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 5], extra: Extra::Accessory(24), weight: 2, stars: 4, start: 606589973, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 5], extra: Extra::Accessory(25), weight: 2, stars: 4, start: 607769549, faces: 3096, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 5], extra: Extra::Accessory(11), weight: 2, stars: 6, start: 608162741, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 5], extra: Extra::Accessory(12), weight: 2, stars: 6, start: 609342317, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 5], extra: Extra::Accessory(13), weight: 2, stars: 6, start: 610521893, faces: 3096, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 5], extra: Extra::Accessory(14), weight: 2, stars: 6, start: 610915085, faces: 6192, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 5], extra: Extra::Accessory(15), weight: 2, stars: 6, start: 611701469, faces: 3096, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 5], extra: Extra::Accessory(16), weight: 2, stars: 6, start: 612094661, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 5], extra: Extra::Accessory(17), weight: 2, stars: 6, start: 613274237, faces: 3096, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 5], extra: Extra::Accessory(18), weight: 2, stars: 6, start: 613667429, faces: 6192, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 5], extra: Extra::Accessory(19), weight: 2, stars: 6, start: 614453813, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 5], extra: Extra::Accessory(20), weight: 2, stars: 6, start: 615633389, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 5], extra: Extra::Accessory(21), weight: 2, stars: 6, start: 616812965, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 5], extra: Extra::Accessory(22), weight: 1, stars: 6, start: 617992541, faces: 3096, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 5], extra: Extra::Accessory(23), weight: 1, stars: 6, start: 618385733, faces: 3096, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 5], extra: Extra::Accessory(26), weight: 2, stars: 6, start: 618778925, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 5], extra: Extra::Accessory(27), weight: 2, stars: 6, start: 619958501, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 5], extra: Extra::Accessory(28), weight: 2, stars: 6, start: 621138077, faces: 3096, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 5], extra: Extra::Accessory(29), weight: 2, stars: 6, start: 621531269, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 0, 6], extra: Extra::Nothing, weight: 2, stars: 1, start: 622710845, faces: 16685, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 1, 6], extra: Extra::Nothing, weight: 2, stars: 2, start: 624829840, faces: 2520, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 6], extra: Extra::Dyed(0), weight: 6, stars: 3, start: 625149880, faces: 383400, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 6], extra: Extra::Dyed(1), weight: 2, stars: 3, start: 673841680, faces: 85200, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 6], extra: Extra::Dyed(2), weight: 2, stars: 3, start: 684662080, faces: 17040, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 6], extra: Extra::Dyed(3), weight: 1, stars: 3, start: 686826160, faces: 8520, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 6], extra: Extra::Accessory(3), weight: 2, stars: 2, start: 687908200, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 6], extra: Extra::Accessory(4), weight: 2, stars: 2, start: 688113940, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 6], extra: Extra::Accessory(5), weight: 2, stars: 2, start: 688319680, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 6], extra: Extra::Accessory(6), weight: 2, stars: 2, start: 688525420, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 6], extra: Extra::Accessory(7), weight: 2, stars: 2, start: 688731160, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 6], extra: Extra::Accessory(8), weight: 2, stars: 2, start: 688936900, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 6], extra: Extra::Accessory(9), weight: 2, stars: 2, start: 689142640, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 6], extra: Extra::Accessory(10), weight: 2, stars: 2, start: 689211220, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 6], extra: Extra::Accessory(24), weight: 2, stars: 2, start: 689416960, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 6], extra: Extra::Accessory(25), weight: 2, stars: 2, start: 689622700, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 6], extra: Extra::Accessory(11), weight: 2, stars: 4, start: 689691280, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 6], extra: Extra::Accessory(12), weight: 2, stars: 4, start: 689897020, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 6], extra: Extra::Accessory(13), weight: 2, stars: 4, start: 690102760, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 6], extra: Extra::Accessory(14), weight: 2, stars: 4, start: 690171340, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 6], extra: Extra::Accessory(15), weight: 2, stars: 4, start: 690308500, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 6], extra: Extra::Accessory(16), weight: 2, stars: 4, start: 690377080, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 6], extra: Extra::Accessory(17), weight: 2, stars: 4, start: 690582820, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 6], extra: Extra::Accessory(18), weight: 2, stars: 4, start: 690651400, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 6], extra: Extra::Accessory(19), weight: 2, stars: 4, start: 690788560, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 6], extra: Extra::Accessory(20), weight: 2, stars: 4, start: 690994300, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 6], extra: Extra::Accessory(21), weight: 2, stars: 4, start: 691200040, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 6], extra: Extra::Accessory(22), weight: 1, stars: 4, start: 691405780, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 6], extra: Extra::Accessory(23), weight: 1, stars: 4, start: 691474360, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 6], extra: Extra::Accessory(26), weight: 2, stars: 4, start: 691542940, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 6], extra: Extra::Accessory(27), weight: 2, stars: 4, start: 691748680, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 6], extra: Extra::Accessory(28), weight: 2, stars: 4, start: 691954420, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 6], extra: Extra::Accessory(29), weight: 2, stars: 4, start: 692023000, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 0, 7], extra: Extra::Nothing, weight: 2, stars: 1, start: 692228740, faces: 3760, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 1, 7], extra: Extra::Nothing, weight: 2, stars: 2, start: 692706260, faces: 840, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 7], extra: Extra::Dyed(0), weight: 6, stars: 3, start: 692812940, faces: 86400, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 7], extra: Extra::Dyed(1), weight: 2, stars: 3, start: 703785740, faces: 19200, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 7], extra: Extra::Dyed(2), weight: 2, stars: 3, start: 706224140, faces: 3840, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 7], extra: Extra::Dyed(3), weight: 1, stars: 3, start: 706711820, faces: 1920, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 7], extra: Extra::Accessory(3), weight: 2, stars: 2, start: 706955660, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 7], extra: Extra::Accessory(4), weight: 2, stars: 2, start: 707024240, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 7], extra: Extra::Accessory(5), weight: 2, stars: 2, start: 707092820, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 7], extra: Extra::Accessory(6), weight: 2, stars: 2, start: 707161400, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 7], extra: Extra::Accessory(7), weight: 2, stars: 2, start: 707229980, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 7], extra: Extra::Accessory(8), weight: 2, stars: 2, start: 707298560, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 7], extra: Extra::Accessory(9), weight: 2, stars: 2, start: 707367140, faces: 180, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 7], extra: Extra::Accessory(10), weight: 2, stars: 2, start: 707390000, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 7], extra: Extra::Accessory(24), weight: 2, stars: 2, start: 707458580, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 7], extra: Extra::Accessory(25), weight: 2, stars: 2, start: 707527160, faces: 180, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 7], extra: Extra::Accessory(11), weight: 2, stars: 4, start: 707550020, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 7], extra: Extra::Accessory(12), weight: 2, stars: 4, start: 707618600, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 7], extra: Extra::Accessory(13), weight: 2, stars: 4, start: 707687180, faces: 180, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 7], extra: Extra::Accessory(14), weight: 2, stars: 4, start: 707710040, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 7], extra: Extra::Accessory(15), weight: 2, stars: 4, start: 707755760, faces: 180, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 7], extra: Extra::Accessory(16), weight: 2, stars: 4, start: 707778620, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 7], extra: Extra::Accessory(17), weight: 2, stars: 4, start: 707847200, faces: 180, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 7], extra: Extra::Accessory(18), weight: 2, stars: 4, start: 707870060, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 7], extra: Extra::Accessory(19), weight: 2, stars: 4, start: 707915780, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 7], extra: Extra::Accessory(20), weight: 2, stars: 4, start: 707984360, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 7], extra: Extra::Accessory(21), weight: 2, stars: 4, start: 708052940, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 7], extra: Extra::Accessory(22), weight: 1, stars: 4, start: 708121520, faces: 180, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 7], extra: Extra::Accessory(23), weight: 1, stars: 4, start: 708144380, faces: 180, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 7], extra: Extra::Accessory(26), weight: 2, stars: 4, start: 708167240, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 7], extra: Extra::Accessory(27), weight: 2, stars: 4, start: 708235820, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 7], extra: Extra::Accessory(28), weight: 2, stars: 4, start: 708304400, faces: 180, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 7], extra: Extra::Accessory(29), weight: 2, stars: 4, start: 708327260, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 0, 8], extra: Extra::Nothing, weight: 2, stars: 2, start: 708395840, faces: 7520, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 1, 8], extra: Extra::Nothing, weight: 2, stars: 3, start: 709350880, faces: 1680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 8], extra: Extra::Dyed(0), weight: 6, stars: 4, start: 709564240, faces: 172800, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 8], extra: Extra::Dyed(1), weight: 2, stars: 4, start: 731509840, faces: 38400, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 8], extra: Extra::Dyed(2), weight: 2, stars: 4, start: 736386640, faces: 7680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 2, 8], extra: Extra::Dyed(3), weight: 1, stars: 4, start: 737362000, faces: 3840, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 8], extra: Extra::Accessory(3), weight: 2, stars: 3, start: 737849680, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 8], extra: Extra::Accessory(4), weight: 2, stars: 3, start: 737986840, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 8], extra: Extra::Accessory(5), weight: 2, stars: 3, start: 738124000, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 8], extra: Extra::Accessory(6), weight: 2, stars: 3, start: 738261160, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 8], extra: Extra::Accessory(7), weight: 2, stars: 3, start: 738398320, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 8], extra: Extra::Accessory(8), weight: 2, stars: 3, start: 738535480, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 8], extra: Extra::Accessory(9), weight: 2, stars: 3, start: 738672640, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 8], extra: Extra::Accessory(10), weight: 2, stars: 3, start: 738718360, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 8], extra: Extra::Accessory(24), weight: 2, stars: 3, start: 738855520, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 1, 0, 8], extra: Extra::Accessory(25), weight: 2, stars: 3, start: 738992680, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 8], extra: Extra::Accessory(11), weight: 2, stars: 5, start: 739038400, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 8], extra: Extra::Accessory(12), weight: 2, stars: 5, start: 739175560, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 8], extra: Extra::Accessory(13), weight: 2, stars: 5, start: 739312720, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 8], extra: Extra::Accessory(14), weight: 2, stars: 5, start: 739358440, faces: 720, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 8], extra: Extra::Accessory(15), weight: 2, stars: 5, start: 739449880, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 8], extra: Extra::Accessory(16), weight: 2, stars: 5, start: 739495600, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 8], extra: Extra::Accessory(17), weight: 2, stars: 5, start: 739632760, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 8], extra: Extra::Accessory(18), weight: 2, stars: 5, start: 739678480, faces: 720, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 8], extra: Extra::Accessory(19), weight: 2, stars: 5, start: 739769920, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 8], extra: Extra::Accessory(20), weight: 2, stars: 5, start: 739907080, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 8], extra: Extra::Accessory(21), weight: 2, stars: 5, start: 740044240, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 8], extra: Extra::Accessory(22), weight: 1, stars: 5, start: 740181400, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 8], extra: Extra::Accessory(23), weight: 1, stars: 5, start: 740227120, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 8], extra: Extra::Accessory(26), weight: 2, stars: 5, start: 740272840, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 8], extra: Extra::Accessory(27), weight: 2, stars: 5, start: 740410000, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 8], extra: Extra::Accessory(28), weight: 2, stars: 5, start: 740547160, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 2, 0, 8], extra: Extra::Accessory(29), weight: 2, stars: 5, start: 740592880, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 0, 0], extra: Extra::MoreHaircuts, weight: 4, stars: 0, start: 740730040, faces: 5824, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 0, 0], extra: Extra::MoreHaircutsCat, weight: 1, stars: 0, start: 741469688, faces: 1260, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 0, 1], extra: Extra::MoreHaircuts, weight: 4, stars: 1, start: 741629708, faces: 1536, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 0], extra: Extra::Tape(0), weight: 3, stars: 1, start: 741824780, faces: 29464, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 0], extra: Extra::Tape(1), weight: 4, stars: 1, start: 745566708, faces: 46736, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 0], extra: Extra::Tape(2), weight: 2, stars: 1, start: 751502180, faces: 18288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 0], extra: Extra::Tape(3), weight: 1, stars: 1, start: 753824756, faces: 17272, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 1], extra: Extra::Tape(0), weight: 3, stars: 2, start: 756018300, faces: 5568, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 1], extra: Extra::Tape(1), weight: 4, stars: 2, start: 756725436, faces: 8832, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 1], extra: Extra::Tape(2), weight: 2, stars: 2, start: 757847100, faces: 3456, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 1], extra: Extra::Tape(3), weight: 1, stars: 2, start: 758286012, faces: 3264, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 3], extra: Extra::Tape(0), weight: 3, stars: 3, start: 758700540, faces: 928, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 3], extra: Extra::Tape(1), weight: 4, stars: 3, start: 758818396, faces: 1472, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 3], extra: Extra::Tape(2), weight: 2, stars: 3, start: 759005340, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 3], extra: Extra::Tape(3), weight: 1, stars: 3, start: 759078492, faces: 544, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 4], extra: Extra::Tape(0), weight: 3, stars: 4, start: 759147580, faces: 68904, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 4], extra: Extra::Tape(1), weight: 4, stars: 4, start: 767898388, faces: 109296, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 4], extra: Extra::Tape(2), weight: 2, stars: 4, start: 781778980, faces: 42768, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 4], extra: Extra::Tape(3), weight: 1, stars: 4, start: 787210516, faces: 40392, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 5], extra: Extra::Tape(0), weight: 3, stars: 4, start: 792340300, faces: 119712, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 5], extra: Extra::Tape(1), weight: 4, stars: 4, start: 807543724, faces: 189888, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 5], extra: Extra::Tape(2), weight: 2, stars: 4, start: 831659500, faces: 74304, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 5], extra: Extra::Tape(3), weight: 1, stars: 4, start: 841096108, faces: 70176, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 6], extra: Extra::Tape(0), weight: 3, stars: 2, start: 850008460, faces: 20880, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 6], extra: Extra::Tape(1), weight: 4, stars: 2, start: 852660220, faces: 33120, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 6], extra: Extra::Tape(2), weight: 2, stars: 2, start: 856866460, faces: 12960, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 6], extra: Extra::Tape(3), weight: 1, stars: 2, start: 858512380, faces: 12240, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 7], extra: Extra::Tape(0), weight: 3, stars: 2, start: 860066860, faces: 6960, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 7], extra: Extra::Tape(1), weight: 4, stars: 2, start: 860950780, faces: 11040, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 7], extra: Extra::Tape(2), weight: 2, stars: 2, start: 862352860, faces: 4320, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 7], extra: Extra::Tape(3), weight: 1, stars: 2, start: 862901500, faces: 4080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 8], extra: Extra::Tape(0), weight: 3, stars: 3, start: 863419660, faces: 13920, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 8], extra: Extra::Tape(1), weight: 4, stars: 3, start: 865187500, faces: 22080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 8], extra: Extra::Tape(2), weight: 2, stars: 3, start: 867991660, faces: 8640, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 3, parts: [0, 0, 3, 8], extra: Extra::Tape(3), weight: 1, stars: 3, start: 869088940, faces: 8160, first_pair: 0, pairs: 127, named: 115 },
];

/// Which way a Peek looks in.
pub static POSES: [Part; 4] = [
    Part { name: "Front", chance: 907, stars: 0 },
    Part { name: "Turned", chance: 45, stars: 1 },
    Part { name: "Hanging", chance: 45, stars: 1 },
    Part { name: "Stepping in", chance: 3, stars: 5 },
];

/// How special the thing is that a Peek wears.
pub static WEAR: [Part; 3] = [
    Part { name: "Nothing", chance: 845, stars: 0 },
    Part { name: "Something small", chance: 120, stars: 1 },
    Part { name: "Something special", chance: 35, stars: 3 },
];

/// The kinds of head.
pub static HEADS: [Part; 4] = [
    Part { name: "Plain hair", chance: 840, stars: 0 },
    Part { name: "Ears or a tuft", chance: 120, stars: 1 },
    Part { name: "Dyed hair", chance: 40, stars: 2 },
    Part { name: "Tape in the hair", chance: 0, stars: 1 },
];

/// The kinds of eyes, and what is around them.
pub static EYES: [Part; 9] = [
    Part { name: "Both open", chance: 879, stars: 0 },
    Part { name: "Wink or twitch", chance: 100, stars: 1 },
    Part { name: "Boom", chance: 1, stars: 5 },
    Part { name: "UwU", chance: 20, stars: 2 },
    Part { name: "Tears", chance: 0, stars: 3 },
    Part { name: "Cheek sticker", chance: 0, stars: 3 },
    Part { name: "Knitted muffler", chance: 0, stars: 1 },
    Part { name: "Muffler up to the nose", chance: 0, stars: 1 },
    Part { name: "Muffler with a hanging end", chance: 0, stars: 2 },
];

/// The ranks, from the most common to the rarest.
pub static RANKS: [Rank; 5] = [
    Rank { name: "Common", chance: 565.8901794, room: 1630815 },
    Rank { name: "Uncommon", chance: 240.982644, room: 3231270 },
    Rank { name: "Rare", chance: 136.3211034, room: 273552110 },
    Rank { name: "Epic", chance: 51.7119284, room: 76153920 },
    Rank { name: "Mythic", chance: 5.0941448, room: 19538040 },
];

/// A walk goes over all Peeks of one set, rank and range of colours. Every step changes the face and the hair.
pub(crate) static WALKS: [Walk; 14] = [
    Walk { set: 1, rank: 0, first_pair: 0, pairs: 115, pair_step: 96, faces: 14181, face_step: 8764 },
    Walk { set: 1, rank: 1, first_pair: 0, pairs: 115, pair_step: 96, faces: 25050, face_step: 15487 },
    Walk { set: 1, rank: 2, first_pair: 0, pairs: 115, pair_step: 96, faces: 70802, face_step: 43759 },
    Walk { set: 1, rank: 3, first_pair: 0, pairs: 115, pair_step: 96, faces: 102840, face_step: 63559 },
    Walk { set: 1, rank: 4, first_pair: 0, pairs: 115, pair_step: 96, faces: 123792, face_step: 76511 },
    Walk { set: 2, rank: 1, first_pair: 0, pairs: 115, pair_step: 96, faces: 3048, face_step: 1885 },
    Walk { set: 2, rank: 2, first_pair: 0, pairs: 115, pair_step: 96, faces: 2307912, face_step: 1426369 },
    Walk { set: 2, rank: 3, first_pair: 0, pairs: 115, pair_step: 96, faces: 559368, face_step: 345709 },
    Walk { set: 2, rank: 4, first_pair: 0, pairs: 115, pair_step: 96, faces: 46104, face_step: 28495 },
    Walk { set: 3, rank: 0, first_pair: 0, pairs: 115, pair_step: 96, faces: 7084, face_step: 4379 },
    Walk { set: 3, rank: 1, first_pair: 0, pairs: 115, pair_step: 96, faces: 133741, face_step: 82656 },
    Walk { set: 3, rank: 2, first_pair: 0, pairs: 115, pair_step: 96, faces: 156320, face_step: 96611 },
    Walk { set: 3, rank: 3, first_pair: 0, pairs: 115, pair_step: 96, faces: 1857316, face_step: 1147885 },
    Walk { set: 3, rank: 4, first_pair: 0, pairs: 115, pair_step: 96, faces: 1443822, face_step: 892331 },
];

/// For each set, how many of every 10,000 ids that count up get each rank.
pub(crate) static QUOTAS: [[u32; 5]; 3] = [
    [5659, 2680, 1124, 486, 51],
    [5659, 2410, 1363, 517, 51],
    [5246, 2599, 1434, 669, 52],
];
