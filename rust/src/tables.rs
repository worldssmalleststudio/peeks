// Written by design/settle.mjs. Do not change it by hand.

use crate::{Accessory, Block, Extra, Mark, Over, Part, Rank, Tape, Track, Walk};

/// The starting number. It goes in front of every text before hashing.
pub(crate) const SALT: &str = "peeks 14374:";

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
pub(crate) static HAIRCUTS: [&[u8; 12]; 187] = [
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
    b"667755557766", b"445566554433", b"556677665544", b"223344556666", b"334455667777", b"666655443322",
    b"777766554433", b"222444446666", b"333555557777", b"666644444222", b"777755555333", b"333333335666",
    b"444444446777", b"666533333333", b"777644444444", b"345634563456", b"456745674567", b"654365436543",
    b"765476547654", b"354635364545", b"465746475656", b"545463536453", b"656574647564", b"462546254625",
    b"573657365736", b"526452645264", b"637563756375", b"553355335533", b"664466446644", b"775577557755",
    b"335533553355", b"446644664466", b"557755775577", b"336633336633", b"447744447744", b"455664455664",
    b"566775566775", b"466554466554", b"577665577665", b"345543345543", b"456654456654", b"567765567765",
    b"777774477777", b"552255555555", b"663366666666", b"774477777777", b"555555552255", b"666666663366",
    b"777777774477", b"333663333333", b"444774444444", b"333333366333", b"444444477444", b"222222345653",
    b"333333456764", b"356543222222", b"467654333333", b"555525552555", b"666636663666", b"777747774777",
    b"555255525555", b"666366636666", b"777477747777", b"666654322222", b"777765433333", b"222223456666",
    b"333334567777",
];

/// The ones that leave room for any eyes above a muffler.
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
pub(crate) const NEWEST_SET: u32 = 1;

/// The set for a call that does not ask for one. It stays the same until a new major version.
pub(crate) const DEFAULT_SET: u32 = 1;

/// How many different Peeks there are.
pub(crate) const COUNT: u32 = 968448279;

/// For each set, how many of 10,000 texts, and of 10,000 ids that count up, get each kind.
pub(crate) static CHANCES: [&[u32]; 1] = [
    &[5228, 1080, 350, 850, 400, 650, 100, 200, 100, 60, 40, 50, 160, 60, 40, 250, 100, 2, 40, 90, 60, 40, 9, 15, 5, 10, 11],
];

/// A block is one drawing in a range of colour pairs. They are in the order of their numbers.
pub(crate) static BLOCKS: [Block; 653] = [
    Block { set: 1, kind: 0, parts: [0, 0, 0, 0], extra: Extra::Nothing, stars: 0, start: 0, faces: 17017, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 0, parts: [0, 0, 0, 1], extra: Extra::Nothing, stars: 0, start: 2161159, faces: 4488, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 0, parts: [0, 0, 1, 0], extra: Extra::Nothing, stars: 0, start: 2731135, faces: 5334, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 0, parts: [0, 0, 1, 1], extra: Extra::Nothing, stars: 0, start: 3408553, faces: 1008, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 0, parts: [0, 0, 0, 0], extra: Extra::CatMouth, stars: 0, start: 3536569, faces: 4248, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(3), stars: 1, start: 4076065, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(4), stars: 1, start: 4366387, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(5), stars: 1, start: 4656709, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(6), stars: 1, start: 4947031, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(7), stars: 1, start: 5237353, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(8), stars: 1, start: 5527675, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(9), stars: 1, start: 5817997, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(10), stars: 1, start: 5914771, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(24), stars: 1, start: 6205093, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(25), stars: 1, start: 6495415, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(3), stars: 1, start: 6592189, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(4), stars: 1, start: 6647053, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(5), stars: 1, start: 6701917, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(6), stars: 1, start: 6756781, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(7), stars: 1, start: 6811645, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(8), stars: 1, start: 6866509, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(9), stars: 1, start: 6921373, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(10), stars: 1, start: 6939661, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(24), stars: 1, start: 6994525, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(25), stars: 1, start: 7049389, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 2, parts: [0, 1, 0, 0], extra: Extra::Accessory(30), stars: 1, start: 7067677, faces: 810, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 2, parts: [0, 1, 0, 0], extra: Extra::Accessory(31), stars: 1, start: 7170547, faces: 810, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 2, parts: [0, 1, 0, 0], extra: Extra::Accessory(32), stars: 1, start: 7273417, faces: 810, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 2, parts: [0, 1, 1, 0], extra: Extra::Accessory(30), stars: 1, start: 7376287, faces: 756, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 2, parts: [0, 1, 1, 0], extra: Extra::Accessory(31), stars: 1, start: 7472299, faces: 756, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 2, parts: [0, 1, 1, 0], extra: Extra::Accessory(32), stars: 1, start: 7568311, faces: 756, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 3, parts: [0, 0, 3, 0], extra: Extra::Tape(0), stars: 1, start: 7664323, faces: 29464, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 3, parts: [0, 0, 3, 0], extra: Extra::Tape(1), stars: 1, start: 11406251, faces: 46736, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 3, parts: [0, 0, 3, 0], extra: Extra::Tape(2), stars: 1, start: 17341723, faces: 18288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 3, parts: [0, 0, 3, 0], extra: Extra::Tape(3), stars: 1, start: 19664299, faces: 17272, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 3, parts: [0, 0, 3, 1], extra: Extra::Tape(0), stars: 1, start: 21857843, faces: 5568, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 3, parts: [0, 0, 3, 1], extra: Extra::Tape(1), stars: 1, start: 22564979, faces: 8832, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 3, parts: [0, 0, 3, 1], extra: Extra::Tape(2), stars: 1, start: 23686643, faces: 3456, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 3, parts: [0, 0, 3, 1], extra: Extra::Tape(3), stars: 1, start: 24125555, faces: 3264, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 4, parts: [0, 0, 0, 6], extra: Extra::Nothing, stars: 1, start: 24540083, faces: 16685, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 4, parts: [0, 0, 0, 7], extra: Extra::Nothing, stars: 1, start: 26659078, faces: 3760, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 4, parts: [0, 0, 1, 6], extra: Extra::Nothing, stars: 1, start: 27136598, faces: 2520, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 4, parts: [0, 0, 1, 7], extra: Extra::Nothing, stars: 1, start: 27456638, faces: 840, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 5, parts: [1, 0, 1, 0], extra: Extra::Nothing, stars: 1, start: 27563318, faces: 10668, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 5, parts: [1, 0, 1, 1], extra: Extra::Nothing, stars: 1, start: 28918154, faces: 2016, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 5, parts: [2, 0, 1, 0], extra: Extra::Nothing, stars: 1, start: 29174186, faces: 5334, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 5, parts: [2, 0, 1, 1], extra: Extra::Nothing, stars: 1, start: 29851604, faces: 1008, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 6, parts: [0, 0, 0, 3], extra: Extra::Nothing, stars: 2, start: 29979620, faces: 472, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 6, parts: [0, 0, 1, 3], extra: Extra::Nothing, stars: 2, start: 30039564, faces: 168, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 7, parts: [0, 0, 2, 0], extra: Extra::Dyed(0), stars: 2, start: 30060900, faces: 2263140, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 7, parts: [0, 0, 2, 1], extra: Extra::Dyed(0), stars: 2, start: 317479680, faces: 427680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 8, parts: [0, 0, 2, 0], extra: Extra::Dyed(1), stars: 2, start: 371795040, faces: 502920, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 8, parts: [0, 0, 2, 1], extra: Extra::Dyed(1), stars: 2, start: 435665880, faces: 95040, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 9, parts: [0, 0, 2, 0], extra: Extra::Dyed(2), stars: 2, start: 447735960, faces: 100584, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 9, parts: [0, 0, 2, 1], extra: Extra::Dyed(2), stars: 2, start: 460510128, faces: 19008, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 10, parts: [0, 0, 2, 0], extra: Extra::Dyed(3), stars: 2, start: 462924144, faces: 50292, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 10, parts: [0, 0, 2, 1], extra: Extra::Dyed(3), stars: 2, start: 469311228, faces: 9504, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 11, parts: [0, 0, 0, 8], extra: Extra::Nothing, stars: 2, start: 470518236, faces: 7520, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 11, parts: [0, 0, 1, 8], extra: Extra::Nothing, stars: 2, start: 471473276, faces: 1680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 0], extra: Extra::Accessory(3), stars: 2, start: 471686636, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 0], extra: Extra::Accessory(4), stars: 2, start: 472267280, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 0], extra: Extra::Accessory(5), stars: 2, start: 472847924, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 0], extra: Extra::Accessory(6), stars: 2, start: 473428568, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 0], extra: Extra::Accessory(7), stars: 2, start: 474009212, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 0], extra: Extra::Accessory(8), stars: 2, start: 474589856, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 0], extra: Extra::Accessory(9), stars: 2, start: 475170500, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 0], extra: Extra::Accessory(10), stars: 2, start: 475364048, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 0], extra: Extra::Accessory(24), stars: 2, start: 475944692, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 0], extra: Extra::Accessory(25), stars: 2, start: 476525336, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 1], extra: Extra::Accessory(3), stars: 2, start: 476718884, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 1], extra: Extra::Accessory(4), stars: 2, start: 476828612, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 1], extra: Extra::Accessory(5), stars: 2, start: 476938340, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 1], extra: Extra::Accessory(6), stars: 2, start: 477048068, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 1], extra: Extra::Accessory(7), stars: 2, start: 477157796, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 1], extra: Extra::Accessory(8), stars: 2, start: 477267524, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 1], extra: Extra::Accessory(9), stars: 2, start: 477377252, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 1], extra: Extra::Accessory(10), stars: 2, start: 477413828, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 1], extra: Extra::Accessory(24), stars: 2, start: 477523556, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 1], extra: Extra::Accessory(25), stars: 2, start: 477633284, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 0], extra: Extra::Accessory(3), stars: 2, start: 477669860, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 0], extra: Extra::Accessory(4), stars: 2, start: 477960182, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 0], extra: Extra::Accessory(5), stars: 2, start: 478250504, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 0], extra: Extra::Accessory(6), stars: 2, start: 478540826, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 0], extra: Extra::Accessory(7), stars: 2, start: 478831148, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 0], extra: Extra::Accessory(8), stars: 2, start: 479121470, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 0], extra: Extra::Accessory(9), stars: 2, start: 479411792, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 0], extra: Extra::Accessory(10), stars: 2, start: 479508566, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 0], extra: Extra::Accessory(24), stars: 2, start: 479798888, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 0], extra: Extra::Accessory(25), stars: 2, start: 480089210, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 1], extra: Extra::Accessory(3), stars: 2, start: 480185984, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 1], extra: Extra::Accessory(4), stars: 2, start: 480240848, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 1], extra: Extra::Accessory(5), stars: 2, start: 480295712, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 1], extra: Extra::Accessory(6), stars: 2, start: 480350576, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 1], extra: Extra::Accessory(7), stars: 2, start: 480405440, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 1], extra: Extra::Accessory(8), stars: 2, start: 480460304, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 1], extra: Extra::Accessory(9), stars: 2, start: 480515168, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 1], extra: Extra::Accessory(10), stars: 2, start: 480533456, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 1], extra: Extra::Accessory(24), stars: 2, start: 480588320, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 1], extra: Extra::Accessory(25), stars: 2, start: 480643184, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 0], extra: Extra::Accessory(30), stars: 2, start: 480661472, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 0], extra: Extra::Accessory(31), stars: 2, start: 480867212, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 0, 0], extra: Extra::Accessory(32), stars: 2, start: 481072952, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 1, 0], extra: Extra::Accessory(30), stars: 2, start: 481278692, faces: 1512, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 1, 0], extra: Extra::Accessory(31), stars: 2, start: 481470716, faces: 1512, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [1, 1, 1, 0], extra: Extra::Accessory(32), stars: 2, start: 481662740, faces: 1512, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 0], extra: Extra::Accessory(30), stars: 2, start: 481854764, faces: 810, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 0], extra: Extra::Accessory(31), stars: 2, start: 481957634, faces: 810, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 0, 0], extra: Extra::Accessory(32), stars: 2, start: 482060504, faces: 810, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 1, 0], extra: Extra::Accessory(30), stars: 2, start: 482163374, faces: 756, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 1, 0], extra: Extra::Accessory(31), stars: 2, start: 482259386, faces: 756, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 12, parts: [2, 1, 1, 0], extra: Extra::Accessory(32), stars: 2, start: 482355398, faces: 756, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 6], extra: Extra::Accessory(3), stars: 2, start: 482451410, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 6], extra: Extra::Accessory(4), stars: 2, start: 482657150, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 6], extra: Extra::Accessory(5), stars: 2, start: 482862890, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 6], extra: Extra::Accessory(6), stars: 2, start: 483068630, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 6], extra: Extra::Accessory(7), stars: 2, start: 483274370, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 6], extra: Extra::Accessory(8), stars: 2, start: 483480110, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 6], extra: Extra::Accessory(9), stars: 2, start: 483685850, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 6], extra: Extra::Accessory(10), stars: 2, start: 483754430, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 6], extra: Extra::Accessory(24), stars: 2, start: 483960170, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 6], extra: Extra::Accessory(25), stars: 2, start: 484165910, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 7], extra: Extra::Accessory(3), stars: 2, start: 484234490, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 7], extra: Extra::Accessory(4), stars: 2, start: 484303070, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 7], extra: Extra::Accessory(5), stars: 2, start: 484371650, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 7], extra: Extra::Accessory(6), stars: 2, start: 484440230, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 7], extra: Extra::Accessory(7), stars: 2, start: 484508810, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 7], extra: Extra::Accessory(8), stars: 2, start: 484577390, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 7], extra: Extra::Accessory(9), stars: 2, start: 484645970, faces: 180, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 7], extra: Extra::Accessory(10), stars: 2, start: 484668830, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 7], extra: Extra::Accessory(24), stars: 2, start: 484737410, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 13, parts: [0, 1, 0, 7], extra: Extra::Accessory(25), stars: 2, start: 484805990, faces: 180, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 14, parts: [0, 0, 3, 6], extra: Extra::Tape(0), stars: 2, start: 484828850, faces: 20880, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 14, parts: [0, 0, 3, 6], extra: Extra::Tape(1), stars: 2, start: 487480610, faces: 33120, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 14, parts: [0, 0, 3, 6], extra: Extra::Tape(2), stars: 2, start: 491686850, faces: 12960, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 14, parts: [0, 0, 3, 6], extra: Extra::Tape(3), stars: 2, start: 493332770, faces: 12240, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 14, parts: [0, 0, 3, 7], extra: Extra::Tape(0), stars: 2, start: 494887250, faces: 6960, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 14, parts: [0, 0, 3, 7], extra: Extra::Tape(1), stars: 2, start: 495771170, faces: 11040, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 14, parts: [0, 0, 3, 7], extra: Extra::Tape(2), stars: 2, start: 497173250, faces: 4320, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 14, parts: [0, 0, 3, 7], extra: Extra::Tape(3), stars: 2, start: 497721890, faces: 4080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 0], extra: Extra::Accessory(11), stars: 3, start: 498240050, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 0], extra: Extra::Accessory(12), stars: 3, start: 498530372, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 0], extra: Extra::Accessory(13), stars: 3, start: 498820694, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 0], extra: Extra::Accessory(14), stars: 3, start: 498917468, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 0], extra: Extra::Accessory(15), stars: 3, start: 499111016, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 0], extra: Extra::Accessory(16), stars: 3, start: 499207790, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 0], extra: Extra::Accessory(17), stars: 3, start: 499498112, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 0], extra: Extra::Accessory(18), stars: 3, start: 499594886, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 0], extra: Extra::Accessory(19), stars: 3, start: 499788434, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 0], extra: Extra::Accessory(20), stars: 3, start: 500078756, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 0], extra: Extra::Accessory(21), stars: 3, start: 500369078, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 0], extra: Extra::Accessory(22), stars: 3, start: 500659400, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 0], extra: Extra::Accessory(23), stars: 3, start: 500756174, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 0], extra: Extra::Accessory(26), stars: 3, start: 500852948, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 0], extra: Extra::Accessory(27), stars: 3, start: 501143270, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 0], extra: Extra::Accessory(28), stars: 3, start: 501433592, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 0], extra: Extra::Accessory(29), stars: 3, start: 501530366, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 1], extra: Extra::Accessory(11), stars: 3, start: 501820688, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 1], extra: Extra::Accessory(12), stars: 3, start: 501875552, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 1], extra: Extra::Accessory(13), stars: 3, start: 501930416, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 1], extra: Extra::Accessory(14), stars: 3, start: 501948704, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 1], extra: Extra::Accessory(15), stars: 3, start: 501985280, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 1], extra: Extra::Accessory(16), stars: 3, start: 502003568, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 1], extra: Extra::Accessory(17), stars: 3, start: 502058432, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 1], extra: Extra::Accessory(18), stars: 3, start: 502076720, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 1], extra: Extra::Accessory(19), stars: 3, start: 502113296, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 1], extra: Extra::Accessory(20), stars: 3, start: 502168160, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 1], extra: Extra::Accessory(21), stars: 3, start: 502223024, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 1], extra: Extra::Accessory(22), stars: 3, start: 502277888, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 1], extra: Extra::Accessory(23), stars: 3, start: 502296176, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 1], extra: Extra::Accessory(26), stars: 3, start: 502314464, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 1], extra: Extra::Accessory(27), stars: 3, start: 502369328, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 1], extra: Extra::Accessory(28), stars: 3, start: 502424192, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 15, parts: [0, 2, 0, 1], extra: Extra::Accessory(29), stars: 3, start: 502442480, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 16, parts: [0, 2, 0, 0], extra: Extra::Accessory(0), stars: 3, start: 502497344, faces: 135, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 16, parts: [0, 2, 0, 0], extra: Extra::Accessory(1), stars: 3, start: 502514489, faces: 135, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 16, parts: [0, 2, 0, 0], extra: Extra::Accessory(33), stars: 3, start: 502531634, faces: 810, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 16, parts: [0, 2, 0, 0], extra: Extra::Accessory(34), stars: 3, start: 502634504, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 16, parts: [0, 2, 1, 0], extra: Extra::Accessory(0), stars: 3, start: 502703084, faces: 126, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 16, parts: [0, 2, 1, 0], extra: Extra::Accessory(1), stars: 3, start: 502719086, faces: 126, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 16, parts: [0, 2, 1, 0], extra: Extra::Accessory(33), stars: 3, start: 502735088, faces: 756, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 16, parts: [0, 2, 1, 0], extra: Extra::Accessory(34), stars: 3, start: 502831100, faces: 504, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 17, parts: [0, 2, 0, 1], extra: Extra::Accessory(2), stars: 3, start: 502895108, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 17, parts: [1, 2, 0, 1], extra: Extra::Accessory(2), stars: 4, start: 502896632, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 17, parts: [2, 2, 0, 1], extra: Extra::Accessory(2), stars: 4, start: 502899680, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(11), stars: 4, start: 502901204, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(12), stars: 4, start: 503481848, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(13), stars: 4, start: 504062492, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(14), stars: 4, start: 504256040, faces: 3048, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(15), stars: 4, start: 504643136, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(16), stars: 4, start: 504836684, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(17), stars: 4, start: 505417328, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(18), stars: 4, start: 505610876, faces: 3048, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(19), stars: 4, start: 505997972, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(20), stars: 4, start: 506578616, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(21), stars: 4, start: 507159260, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(22), stars: 4, start: 507739904, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(23), stars: 4, start: 507933452, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(26), stars: 4, start: 508127000, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(27), stars: 4, start: 508707644, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(28), stars: 4, start: 509288288, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(29), stars: 4, start: 509481836, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 1], extra: Extra::Accessory(11), stars: 4, start: 510062480, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 1], extra: Extra::Accessory(12), stars: 4, start: 510172208, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 1], extra: Extra::Accessory(13), stars: 4, start: 510281936, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 1], extra: Extra::Accessory(14), stars: 4, start: 510318512, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 1], extra: Extra::Accessory(15), stars: 4, start: 510391664, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 1], extra: Extra::Accessory(16), stars: 4, start: 510428240, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 1], extra: Extra::Accessory(17), stars: 4, start: 510537968, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 1], extra: Extra::Accessory(18), stars: 4, start: 510574544, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 1], extra: Extra::Accessory(19), stars: 4, start: 510647696, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 1], extra: Extra::Accessory(20), stars: 4, start: 510757424, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 1], extra: Extra::Accessory(21), stars: 4, start: 510867152, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 1], extra: Extra::Accessory(22), stars: 4, start: 510976880, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 1], extra: Extra::Accessory(23), stars: 4, start: 511013456, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 1], extra: Extra::Accessory(26), stars: 4, start: 511050032, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 1], extra: Extra::Accessory(27), stars: 4, start: 511159760, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 1], extra: Extra::Accessory(28), stars: 4, start: 511269488, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 1], extra: Extra::Accessory(29), stars: 4, start: 511306064, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(11), stars: 4, start: 511415792, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(12), stars: 4, start: 511706114, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(13), stars: 4, start: 511996436, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(14), stars: 4, start: 512093210, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(15), stars: 4, start: 512286758, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(16), stars: 4, start: 512383532, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(17), stars: 4, start: 512673854, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(18), stars: 4, start: 512770628, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(19), stars: 4, start: 512964176, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(20), stars: 4, start: 513254498, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(21), stars: 4, start: 513544820, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(22), stars: 4, start: 513835142, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(23), stars: 4, start: 513931916, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(26), stars: 4, start: 514028690, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(27), stars: 4, start: 514319012, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(28), stars: 4, start: 514609334, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(29), stars: 4, start: 514706108, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 1], extra: Extra::Accessory(11), stars: 4, start: 514996430, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 1], extra: Extra::Accessory(12), stars: 4, start: 515051294, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 1], extra: Extra::Accessory(13), stars: 4, start: 515106158, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 1], extra: Extra::Accessory(14), stars: 4, start: 515124446, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 1], extra: Extra::Accessory(15), stars: 4, start: 515161022, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 1], extra: Extra::Accessory(16), stars: 4, start: 515179310, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 1], extra: Extra::Accessory(17), stars: 4, start: 515234174, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 1], extra: Extra::Accessory(18), stars: 4, start: 515252462, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 1], extra: Extra::Accessory(19), stars: 4, start: 515289038, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 1], extra: Extra::Accessory(20), stars: 4, start: 515343902, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 1], extra: Extra::Accessory(21), stars: 4, start: 515398766, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 1], extra: Extra::Accessory(22), stars: 4, start: 515453630, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 1], extra: Extra::Accessory(23), stars: 4, start: 515471918, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 1], extra: Extra::Accessory(26), stars: 4, start: 515490206, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 1], extra: Extra::Accessory(27), stars: 4, start: 515545070, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 1], extra: Extra::Accessory(28), stars: 4, start: 515599934, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 1], extra: Extra::Accessory(29), stars: 4, start: 515618222, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(0), stars: 4, start: 515673086, faces: 270, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(1), stars: 4, start: 515707376, faces: 270, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(33), stars: 4, start: 515741666, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 0, 0], extra: Extra::Accessory(34), stars: 4, start: 515947406, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 1, 0], extra: Extra::Accessory(0), stars: 4, start: 516084566, faces: 252, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 1, 0], extra: Extra::Accessory(1), stars: 4, start: 516116570, faces: 252, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 1, 0], extra: Extra::Accessory(33), stars: 4, start: 516148574, faces: 1512, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [1, 2, 1, 0], extra: Extra::Accessory(34), stars: 4, start: 516340598, faces: 1008, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(0), stars: 4, start: 516468614, faces: 135, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(1), stars: 4, start: 516485759, faces: 135, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(33), stars: 4, start: 516502904, faces: 810, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 0, 0], extra: Extra::Accessory(34), stars: 4, start: 516605774, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 1, 0], extra: Extra::Accessory(0), stars: 4, start: 516674354, faces: 126, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 1, 0], extra: Extra::Accessory(1), stars: 4, start: 516690356, faces: 126, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 1, 0], extra: Extra::Accessory(33), stars: 4, start: 516706358, faces: 756, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 18, parts: [2, 2, 1, 0], extra: Extra::Accessory(34), stars: 4, start: 516802370, faces: 504, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 19, parts: [0, 0, 0, 4], extra: Extra::Nothing, stars: 3, start: 516866378, faces: 37818, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 19, parts: [0, 0, 0, 5], extra: Extra::Nothing, stars: 3, start: 521669264, faces: 51084, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 19, parts: [0, 0, 1, 4], extra: Extra::Nothing, stars: 3, start: 528156932, faces: 8316, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 19, parts: [0, 0, 1, 5], extra: Extra::Nothing, stars: 3, start: 529213064, faces: 14448, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 4], extra: Extra::Accessory(3), stars: 4, start: 531047960, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 4], extra: Extra::Accessory(4), stars: 4, start: 531726902, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 4], extra: Extra::Accessory(5), stars: 4, start: 532405844, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 4], extra: Extra::Accessory(6), stars: 4, start: 533084786, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 4], extra: Extra::Accessory(7), stars: 4, start: 533763728, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 4], extra: Extra::Accessory(8), stars: 4, start: 534442670, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 4], extra: Extra::Accessory(9), stars: 4, start: 535121612, faces: 1782, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 4], extra: Extra::Accessory(10), stars: 4, start: 535347926, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 4], extra: Extra::Accessory(24), stars: 4, start: 536026868, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 4], extra: Extra::Accessory(25), stars: 4, start: 536705810, faces: 1782, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 5], extra: Extra::Accessory(3), stars: 4, start: 536932124, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 5], extra: Extra::Accessory(4), stars: 4, start: 538111700, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 5], extra: Extra::Accessory(5), stars: 4, start: 539291276, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 5], extra: Extra::Accessory(6), stars: 4, start: 540470852, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 5], extra: Extra::Accessory(7), stars: 4, start: 541650428, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 5], extra: Extra::Accessory(8), stars: 4, start: 542830004, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 5], extra: Extra::Accessory(9), stars: 4, start: 544009580, faces: 3096, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 5], extra: Extra::Accessory(10), stars: 4, start: 544402772, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 5], extra: Extra::Accessory(24), stars: 4, start: 545582348, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 1, 0, 5], extra: Extra::Accessory(25), stars: 4, start: 546761924, faces: 3096, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 0, 3, 4], extra: Extra::Tape(0), stars: 4, start: 547155116, faces: 68904, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 0, 3, 4], extra: Extra::Tape(1), stars: 4, start: 555905924, faces: 109296, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 0, 3, 4], extra: Extra::Tape(2), stars: 4, start: 569786516, faces: 42768, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 0, 3, 4], extra: Extra::Tape(3), stars: 4, start: 575218052, faces: 40392, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 0, 3, 5], extra: Extra::Tape(0), stars: 4, start: 580347836, faces: 119712, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 0, 3, 5], extra: Extra::Tape(1), stars: 4, start: 595551260, faces: 189888, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 0, 3, 5], extra: Extra::Tape(2), stars: 4, start: 619667036, faces: 74304, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 20, parts: [0, 0, 3, 5], extra: Extra::Tape(3), stars: 4, start: 629103644, faces: 70176, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [1, 0, 1, 3], extra: Extra::Nothing, stars: 3, start: 638015996, faces: 336, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [2, 0, 1, 3], extra: Extra::Nothing, stars: 3, start: 638058668, faces: 168, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 3], extra: Extra::Accessory(3), stars: 3, start: 638080004, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 3], extra: Extra::Accessory(4), stars: 3, start: 638089148, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 3], extra: Extra::Accessory(5), stars: 3, start: 638098292, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 3], extra: Extra::Accessory(6), stars: 3, start: 638107436, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 3], extra: Extra::Accessory(7), stars: 3, start: 638116580, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 3], extra: Extra::Accessory(8), stars: 3, start: 638125724, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 3], extra: Extra::Accessory(9), stars: 3, start: 638134868, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 3], extra: Extra::Accessory(10), stars: 3, start: 638137916, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 3], extra: Extra::Accessory(24), stars: 3, start: 638147060, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 3], extra: Extra::Accessory(25), stars: 3, start: 638156204, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [1, 1, 0, 3], extra: Extra::Accessory(3), stars: 4, start: 638159252, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [1, 1, 0, 3], extra: Extra::Accessory(4), stars: 4, start: 638177540, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [1, 1, 0, 3], extra: Extra::Accessory(5), stars: 4, start: 638195828, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [1, 1, 0, 3], extra: Extra::Accessory(6), stars: 4, start: 638214116, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [1, 1, 0, 3], extra: Extra::Accessory(7), stars: 4, start: 638232404, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [1, 1, 0, 3], extra: Extra::Accessory(8), stars: 4, start: 638250692, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [1, 1, 0, 3], extra: Extra::Accessory(9), stars: 4, start: 638268980, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [1, 1, 0, 3], extra: Extra::Accessory(10), stars: 4, start: 638275076, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [1, 1, 0, 3], extra: Extra::Accessory(24), stars: 4, start: 638293364, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [1, 1, 0, 3], extra: Extra::Accessory(25), stars: 4, start: 638311652, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [2, 1, 0, 3], extra: Extra::Accessory(3), stars: 4, start: 638317748, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [2, 1, 0, 3], extra: Extra::Accessory(4), stars: 4, start: 638326892, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [2, 1, 0, 3], extra: Extra::Accessory(5), stars: 4, start: 638336036, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [2, 1, 0, 3], extra: Extra::Accessory(6), stars: 4, start: 638345180, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [2, 1, 0, 3], extra: Extra::Accessory(7), stars: 4, start: 638354324, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [2, 1, 0, 3], extra: Extra::Accessory(8), stars: 4, start: 638363468, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [2, 1, 0, 3], extra: Extra::Accessory(9), stars: 4, start: 638372612, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [2, 1, 0, 3], extra: Extra::Accessory(10), stars: 4, start: 638375660, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [2, 1, 0, 3], extra: Extra::Accessory(24), stars: 4, start: 638384804, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [2, 1, 0, 3], extra: Extra::Accessory(25), stars: 4, start: 638393948, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 8], extra: Extra::Accessory(3), stars: 3, start: 638396996, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 8], extra: Extra::Accessory(4), stars: 3, start: 638534156, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 8], extra: Extra::Accessory(5), stars: 3, start: 638671316, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 8], extra: Extra::Accessory(6), stars: 3, start: 638808476, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 8], extra: Extra::Accessory(7), stars: 3, start: 638945636, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 8], extra: Extra::Accessory(8), stars: 3, start: 639082796, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 8], extra: Extra::Accessory(9), stars: 3, start: 639219956, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 8], extra: Extra::Accessory(10), stars: 3, start: 639265676, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 8], extra: Extra::Accessory(24), stars: 3, start: 639402836, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 1, 0, 8], extra: Extra::Accessory(25), stars: 3, start: 639539996, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 6], extra: Extra::Accessory(11), stars: 4, start: 639585716, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 6], extra: Extra::Accessory(12), stars: 4, start: 639791456, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 6], extra: Extra::Accessory(13), stars: 4, start: 639997196, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 6], extra: Extra::Accessory(14), stars: 4, start: 640065776, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 6], extra: Extra::Accessory(15), stars: 4, start: 640202936, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 6], extra: Extra::Accessory(16), stars: 4, start: 640271516, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 6], extra: Extra::Accessory(17), stars: 4, start: 640477256, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 6], extra: Extra::Accessory(18), stars: 4, start: 640545836, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 6], extra: Extra::Accessory(19), stars: 4, start: 640682996, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 6], extra: Extra::Accessory(20), stars: 4, start: 640888736, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 6], extra: Extra::Accessory(21), stars: 4, start: 641094476, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 6], extra: Extra::Accessory(22), stars: 4, start: 641300216, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 6], extra: Extra::Accessory(23), stars: 4, start: 641368796, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 6], extra: Extra::Accessory(26), stars: 4, start: 641437376, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 6], extra: Extra::Accessory(27), stars: 4, start: 641643116, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 6], extra: Extra::Accessory(28), stars: 4, start: 641848856, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 6], extra: Extra::Accessory(29), stars: 4, start: 641917436, faces: 1620, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 7], extra: Extra::Accessory(11), stars: 4, start: 642123176, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 7], extra: Extra::Accessory(12), stars: 4, start: 642191756, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 7], extra: Extra::Accessory(13), stars: 4, start: 642260336, faces: 180, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 7], extra: Extra::Accessory(14), stars: 4, start: 642283196, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 7], extra: Extra::Accessory(15), stars: 4, start: 642328916, faces: 180, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 7], extra: Extra::Accessory(16), stars: 4, start: 642351776, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 7], extra: Extra::Accessory(17), stars: 4, start: 642420356, faces: 180, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 7], extra: Extra::Accessory(18), stars: 4, start: 642443216, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 7], extra: Extra::Accessory(19), stars: 4, start: 642488936, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 7], extra: Extra::Accessory(20), stars: 4, start: 642557516, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 7], extra: Extra::Accessory(21), stars: 4, start: 642626096, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 7], extra: Extra::Accessory(22), stars: 4, start: 642694676, faces: 180, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 7], extra: Extra::Accessory(23), stars: 4, start: 642717536, faces: 180, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 7], extra: Extra::Accessory(26), stars: 4, start: 642740396, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 7], extra: Extra::Accessory(27), stars: 4, start: 642808976, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 7], extra: Extra::Accessory(28), stars: 4, start: 642877556, faces: 180, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 2, 0, 7], extra: Extra::Accessory(29), stars: 4, start: 642900416, faces: 540, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 3, 3], extra: Extra::Tape(0), stars: 3, start: 642968996, faces: 928, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 3, 3], extra: Extra::Tape(1), stars: 3, start: 643086852, faces: 1472, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 3, 3], extra: Extra::Tape(2), stars: 3, start: 643273796, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 3, 3], extra: Extra::Tape(3), stars: 3, start: 643346948, faces: 544, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 3, 8], extra: Extra::Tape(0), stars: 3, start: 643416036, faces: 13920, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 3, 8], extra: Extra::Tape(1), stars: 3, start: 645183876, faces: 22080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 3, 8], extra: Extra::Tape(2), stars: 3, start: 647988036, faces: 8640, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 3, 8], extra: Extra::Tape(3), stars: 3, start: 649085316, faces: 8160, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 2, 3], extra: Extra::Dyed(0), stars: 4, start: 650121636, faces: 71280, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 2, 3], extra: Extra::Dyed(1), stars: 4, start: 659174196, faces: 15840, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 2, 3], extra: Extra::Dyed(2), stars: 4, start: 661185876, faces: 3168, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 2, 3], extra: Extra::Dyed(3), stars: 4, start: 661588212, faces: 1584, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 2, 6], extra: Extra::Dyed(0), stars: 3, start: 661789380, faces: 383400, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 2, 6], extra: Extra::Dyed(1), stars: 3, start: 710481180, faces: 85200, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 2, 6], extra: Extra::Dyed(2), stars: 3, start: 721301580, faces: 17040, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 2, 6], extra: Extra::Dyed(3), stars: 3, start: 723465660, faces: 8520, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 2, 7], extra: Extra::Dyed(0), stars: 3, start: 724547700, faces: 86400, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 2, 7], extra: Extra::Dyed(1), stars: 3, start: 735520500, faces: 19200, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 2, 7], extra: Extra::Dyed(2), stars: 3, start: 737958900, faces: 3840, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 2, 7], extra: Extra::Dyed(3), stars: 3, start: 738446580, faces: 1920, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 2, 8], extra: Extra::Dyed(0), stars: 4, start: 738690420, faces: 172800, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 2, 8], extra: Extra::Dyed(1), stars: 4, start: 760636020, faces: 38400, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 2, 8], extra: Extra::Dyed(2), stars: 4, start: 765512820, faces: 7680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 21, parts: [0, 0, 2, 8], extra: Extra::Dyed(3), stars: 4, start: 766488180, faces: 3840, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 0, 0, 2], extra: Extra::Nothing, stars: 5, start: 766975860, faces: 135, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 1, 0, 2], extra: Extra::Accessory(3), stars: 6, start: 766993005, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 1, 0, 2], extra: Extra::Accessory(4), stars: 6, start: 766995291, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 1, 0, 2], extra: Extra::Accessory(5), stars: 6, start: 766997577, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 1, 0, 2], extra: Extra::Accessory(6), stars: 6, start: 766999863, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 1, 0, 2], extra: Extra::Accessory(7), stars: 6, start: 767002149, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 1, 0, 2], extra: Extra::Accessory(8), stars: 6, start: 767004435, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 1, 0, 2], extra: Extra::Accessory(9), stars: 6, start: 767006721, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 1, 0, 2], extra: Extra::Accessory(10), stars: 6, start: 767007483, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 1, 0, 2], extra: Extra::Accessory(24), stars: 6, start: 767009769, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 1, 0, 2], extra: Extra::Accessory(25), stars: 6, start: 767012055, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 1, 0, 2], extra: Extra::Accessory(3), stars: 7, start: 767012817, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 1, 0, 2], extra: Extra::Accessory(4), stars: 7, start: 767017389, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 1, 0, 2], extra: Extra::Accessory(5), stars: 7, start: 767021961, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 1, 0, 2], extra: Extra::Accessory(6), stars: 7, start: 767026533, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 1, 0, 2], extra: Extra::Accessory(7), stars: 7, start: 767031105, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 1, 0, 2], extra: Extra::Accessory(8), stars: 7, start: 767035677, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 1, 0, 2], extra: Extra::Accessory(9), stars: 7, start: 767040249, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 1, 0, 2], extra: Extra::Accessory(10), stars: 7, start: 767041773, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 1, 0, 2], extra: Extra::Accessory(24), stars: 7, start: 767046345, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 1, 0, 2], extra: Extra::Accessory(25), stars: 7, start: 767050917, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 1, 0, 2], extra: Extra::Accessory(3), stars: 7, start: 767052441, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 1, 0, 2], extra: Extra::Accessory(4), stars: 7, start: 767054727, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 1, 0, 2], extra: Extra::Accessory(5), stars: 7, start: 767057013, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 1, 0, 2], extra: Extra::Accessory(6), stars: 7, start: 767059299, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 1, 0, 2], extra: Extra::Accessory(7), stars: 7, start: 767061585, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 1, 0, 2], extra: Extra::Accessory(8), stars: 7, start: 767063871, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 1, 0, 2], extra: Extra::Accessory(9), stars: 7, start: 767066157, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 1, 0, 2], extra: Extra::Accessory(10), stars: 7, start: 767066919, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 1, 0, 2], extra: Extra::Accessory(24), stars: 7, start: 767069205, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 1, 0, 2], extra: Extra::Accessory(25), stars: 7, start: 767071491, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 2, 0, 2], extra: Extra::Accessory(11), stars: 8, start: 767072253, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 2, 0, 2], extra: Extra::Accessory(12), stars: 8, start: 767074539, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 2, 0, 2], extra: Extra::Accessory(13), stars: 8, start: 767076825, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 2, 0, 2], extra: Extra::Accessory(14), stars: 8, start: 767077587, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 2, 0, 2], extra: Extra::Accessory(15), stars: 8, start: 767079111, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 2, 0, 2], extra: Extra::Accessory(16), stars: 8, start: 767079873, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 2, 0, 2], extra: Extra::Accessory(17), stars: 8, start: 767082159, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 2, 0, 2], extra: Extra::Accessory(18), stars: 8, start: 767082921, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 2, 0, 2], extra: Extra::Accessory(19), stars: 8, start: 767084445, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 2, 0, 2], extra: Extra::Accessory(20), stars: 8, start: 767086731, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 2, 0, 2], extra: Extra::Accessory(21), stars: 8, start: 767089017, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 2, 0, 2], extra: Extra::Accessory(22), stars: 8, start: 767091303, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 2, 0, 2], extra: Extra::Accessory(23), stars: 8, start: 767092065, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 2, 0, 2], extra: Extra::Accessory(26), stars: 8, start: 767092827, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 2, 0, 2], extra: Extra::Accessory(27), stars: 8, start: 767095113, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 2, 0, 2], extra: Extra::Accessory(28), stars: 8, start: 767097399, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [0, 2, 0, 2], extra: Extra::Accessory(29), stars: 8, start: 767098161, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 2, 0, 2], extra: Extra::Accessory(11), stars: 9, start: 767100447, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 2, 0, 2], extra: Extra::Accessory(12), stars: 9, start: 767105019, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 2, 0, 2], extra: Extra::Accessory(13), stars: 9, start: 767109591, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 2, 0, 2], extra: Extra::Accessory(14), stars: 9, start: 767111115, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 2, 0, 2], extra: Extra::Accessory(15), stars: 9, start: 767114163, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 2, 0, 2], extra: Extra::Accessory(16), stars: 9, start: 767115687, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 2, 0, 2], extra: Extra::Accessory(17), stars: 9, start: 767120259, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 2, 0, 2], extra: Extra::Accessory(18), stars: 9, start: 767121783, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 2, 0, 2], extra: Extra::Accessory(19), stars: 9, start: 767124831, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 2, 0, 2], extra: Extra::Accessory(20), stars: 9, start: 767129403, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 2, 0, 2], extra: Extra::Accessory(21), stars: 9, start: 767133975, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 2, 0, 2], extra: Extra::Accessory(22), stars: 9, start: 767138547, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 2, 0, 2], extra: Extra::Accessory(23), stars: 9, start: 767140071, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 2, 0, 2], extra: Extra::Accessory(26), stars: 9, start: 767141595, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 2, 0, 2], extra: Extra::Accessory(27), stars: 9, start: 767146167, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 2, 0, 2], extra: Extra::Accessory(28), stars: 9, start: 767150739, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [1, 2, 0, 2], extra: Extra::Accessory(29), stars: 9, start: 767152263, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 2, 0, 2], extra: Extra::Accessory(11), stars: 9, start: 767156835, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 2, 0, 2], extra: Extra::Accessory(12), stars: 9, start: 767159121, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 2, 0, 2], extra: Extra::Accessory(13), stars: 9, start: 767161407, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 2, 0, 2], extra: Extra::Accessory(14), stars: 9, start: 767162169, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 2, 0, 2], extra: Extra::Accessory(15), stars: 9, start: 767163693, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 2, 0, 2], extra: Extra::Accessory(16), stars: 9, start: 767164455, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 2, 0, 2], extra: Extra::Accessory(17), stars: 9, start: 767166741, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 2, 0, 2], extra: Extra::Accessory(18), stars: 9, start: 767167503, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 2, 0, 2], extra: Extra::Accessory(19), stars: 9, start: 767169027, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 2, 0, 2], extra: Extra::Accessory(20), stars: 9, start: 767171313, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 2, 0, 2], extra: Extra::Accessory(21), stars: 9, start: 767173599, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 2, 0, 2], extra: Extra::Accessory(22), stars: 9, start: 767175885, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 2, 0, 2], extra: Extra::Accessory(23), stars: 9, start: 767176647, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 2, 0, 2], extra: Extra::Accessory(26), stars: 9, start: 767177409, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 2, 0, 2], extra: Extra::Accessory(27), stars: 9, start: 767179695, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 2, 0, 2], extra: Extra::Accessory(28), stars: 9, start: 767181981, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 22, parts: [2, 2, 0, 2], extra: Extra::Accessory(29), stars: 9, start: 767182743, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 23, parts: [3, 0, 0, 0], extra: Extra::Nothing, stars: 5, start: 767185029, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 23, parts: [3, 0, 0, 1], extra: Extra::Nothing, stars: 5, start: 767239893, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 23, parts: [3, 0, 1, 0], extra: Extra::Nothing, stars: 5, start: 767276469, faces: 1008, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 23, parts: [3, 0, 1, 1], extra: Extra::Nothing, stars: 5, start: 767404485, faces: 672, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 0], extra: Extra::Accessory(3), stars: 6, start: 767489829, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 0], extra: Extra::Accessory(4), stars: 6, start: 768084189, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 0], extra: Extra::Accessory(5), stars: 6, start: 768678549, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 0], extra: Extra::Accessory(6), stars: 6, start: 769272909, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 0], extra: Extra::Accessory(7), stars: 6, start: 769867269, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 0], extra: Extra::Accessory(8), stars: 6, start: 770461629, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 0], extra: Extra::Accessory(9), stars: 6, start: 771055989, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 0], extra: Extra::Accessory(10), stars: 6, start: 771254109, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 0], extra: Extra::Accessory(24), stars: 6, start: 771848469, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 0], extra: Extra::Accessory(25), stars: 6, start: 772442829, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 1], extra: Extra::Accessory(3), stars: 6, start: 772640949, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 1], extra: Extra::Accessory(4), stars: 6, start: 772860405, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 1], extra: Extra::Accessory(5), stars: 6, start: 773079861, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 1], extra: Extra::Accessory(6), stars: 6, start: 773299317, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 1], extra: Extra::Accessory(7), stars: 6, start: 773518773, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 1], extra: Extra::Accessory(8), stars: 6, start: 773738229, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 1], extra: Extra::Accessory(9), stars: 6, start: 773957685, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 1], extra: Extra::Accessory(10), stars: 6, start: 774030837, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 1], extra: Extra::Accessory(24), stars: 6, start: 774250293, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 1, 0, 1], extra: Extra::Accessory(25), stars: 6, start: 774469749, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 0], extra: Extra::Accessory(11), stars: 8, start: 774542901, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 0], extra: Extra::Accessory(12), stars: 8, start: 775137261, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 0], extra: Extra::Accessory(13), stars: 8, start: 775731621, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 0], extra: Extra::Accessory(14), stars: 8, start: 775929741, faces: 3120, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 0], extra: Extra::Accessory(15), stars: 8, start: 776325981, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 0], extra: Extra::Accessory(16), stars: 8, start: 776524101, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 0], extra: Extra::Accessory(17), stars: 8, start: 777118461, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 0], extra: Extra::Accessory(18), stars: 8, start: 777316581, faces: 3120, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 0], extra: Extra::Accessory(19), stars: 8, start: 777712821, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 0], extra: Extra::Accessory(20), stars: 8, start: 778307181, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 0], extra: Extra::Accessory(21), stars: 8, start: 778901541, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 0], extra: Extra::Accessory(22), stars: 8, start: 779495901, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 0], extra: Extra::Accessory(23), stars: 8, start: 779694021, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 0], extra: Extra::Accessory(26), stars: 8, start: 779892141, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 0], extra: Extra::Accessory(27), stars: 8, start: 780486501, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 0], extra: Extra::Accessory(28), stars: 8, start: 781080861, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 0], extra: Extra::Accessory(29), stars: 8, start: 781278981, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 1], extra: Extra::Accessory(11), stars: 8, start: 781873341, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 1], extra: Extra::Accessory(12), stars: 8, start: 782092797, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 1], extra: Extra::Accessory(13), stars: 8, start: 782312253, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 1], extra: Extra::Accessory(14), stars: 8, start: 782385405, faces: 1152, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 1], extra: Extra::Accessory(15), stars: 8, start: 782531709, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 1], extra: Extra::Accessory(16), stars: 8, start: 782604861, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 1], extra: Extra::Accessory(17), stars: 8, start: 782824317, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 1], extra: Extra::Accessory(18), stars: 8, start: 782897469, faces: 1152, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 1], extra: Extra::Accessory(19), stars: 8, start: 783043773, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 1], extra: Extra::Accessory(20), stars: 8, start: 783263229, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 1], extra: Extra::Accessory(21), stars: 8, start: 783482685, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 1], extra: Extra::Accessory(22), stars: 8, start: 783702141, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 1], extra: Extra::Accessory(23), stars: 8, start: 783775293, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 1], extra: Extra::Accessory(26), stars: 8, start: 783848445, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 1], extra: Extra::Accessory(27), stars: 8, start: 784067901, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 1], extra: Extra::Accessory(28), stars: 8, start: 784287357, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 1], extra: Extra::Accessory(29), stars: 8, start: 784360509, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 1], extra: Extra::Accessory(2), stars: 8, start: 784579965, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 0, 0], extra: Extra::Accessory(0), stars: 8, start: 784586061, faces: 108, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 24, parts: [3, 2, 1, 0], extra: Extra::Accessory(0), stars: 8, start: 784599777, faces: 252, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 25, parts: [0, 0, 2, 4], extra: Extra::Dyed(0), stars: 5, start: 784631781, faces: 412560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 25, parts: [0, 0, 2, 4], extra: Extra::Dyed(1), stars: 5, start: 837026901, faces: 91680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 25, parts: [0, 0, 2, 4], extra: Extra::Dyed(2), stars: 5, start: 848670261, faces: 18336, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 25, parts: [0, 0, 2, 4], extra: Extra::Dyed(3), stars: 5, start: 850998933, faces: 9168, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 25, parts: [0, 0, 2, 5], extra: Extra::Dyed(0), stars: 5, start: 852163269, faces: 557280, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 25, parts: [0, 0, 2, 5], extra: Extra::Dyed(1), stars: 5, start: 922937829, faces: 123840, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 25, parts: [0, 0, 2, 5], extra: Extra::Dyed(2), stars: 5, start: 938665509, faces: 24768, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 25, parts: [0, 0, 2, 5], extra: Extra::Dyed(3), stars: 5, start: 941811045, faces: 12384, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 3], extra: Extra::Accessory(11), stars: 5, start: 943383813, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 3], extra: Extra::Accessory(12), stars: 5, start: 943392957, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 3], extra: Extra::Accessory(13), stars: 5, start: 943402101, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 3], extra: Extra::Accessory(14), stars: 5, start: 943405149, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 3], extra: Extra::Accessory(15), stars: 5, start: 943411245, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 3], extra: Extra::Accessory(16), stars: 5, start: 943414293, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 3], extra: Extra::Accessory(17), stars: 5, start: 943423437, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 3], extra: Extra::Accessory(18), stars: 5, start: 943426485, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 3], extra: Extra::Accessory(19), stars: 5, start: 943432581, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 3], extra: Extra::Accessory(20), stars: 5, start: 943441725, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 3], extra: Extra::Accessory(21), stars: 5, start: 943450869, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 3], extra: Extra::Accessory(22), stars: 5, start: 943460013, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 3], extra: Extra::Accessory(23), stars: 5, start: 943463061, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 3], extra: Extra::Accessory(26), stars: 5, start: 943466109, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 3], extra: Extra::Accessory(27), stars: 5, start: 943475253, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 3], extra: Extra::Accessory(28), stars: 5, start: 943484397, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 3], extra: Extra::Accessory(29), stars: 5, start: 943487445, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 4], extra: Extra::Accessory(11), stars: 6, start: 943496589, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 4], extra: Extra::Accessory(12), stars: 6, start: 944175531, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 4], extra: Extra::Accessory(13), stars: 6, start: 944854473, faces: 1782, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 4], extra: Extra::Accessory(14), stars: 6, start: 945080787, faces: 3564, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 4], extra: Extra::Accessory(15), stars: 6, start: 945533415, faces: 1782, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 4], extra: Extra::Accessory(16), stars: 6, start: 945759729, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 4], extra: Extra::Accessory(17), stars: 6, start: 946438671, faces: 1782, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 4], extra: Extra::Accessory(18), stars: 6, start: 946664985, faces: 3564, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 4], extra: Extra::Accessory(19), stars: 6, start: 947117613, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 4], extra: Extra::Accessory(20), stars: 6, start: 947796555, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 4], extra: Extra::Accessory(21), stars: 6, start: 948475497, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 4], extra: Extra::Accessory(22), stars: 6, start: 949154439, faces: 1782, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 4], extra: Extra::Accessory(23), stars: 6, start: 949380753, faces: 1782, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 4], extra: Extra::Accessory(26), stars: 6, start: 949607067, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 4], extra: Extra::Accessory(27), stars: 6, start: 950286009, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 4], extra: Extra::Accessory(28), stars: 6, start: 950964951, faces: 1782, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 4], extra: Extra::Accessory(29), stars: 6, start: 951191265, faces: 5346, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 5], extra: Extra::Accessory(11), stars: 6, start: 951870207, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 5], extra: Extra::Accessory(12), stars: 6, start: 953049783, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 5], extra: Extra::Accessory(13), stars: 6, start: 954229359, faces: 3096, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 5], extra: Extra::Accessory(14), stars: 6, start: 954622551, faces: 6192, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 5], extra: Extra::Accessory(15), stars: 6, start: 955408935, faces: 3096, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 5], extra: Extra::Accessory(16), stars: 6, start: 955802127, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 5], extra: Extra::Accessory(17), stars: 6, start: 956981703, faces: 3096, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 5], extra: Extra::Accessory(18), stars: 6, start: 957374895, faces: 6192, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 5], extra: Extra::Accessory(19), stars: 6, start: 958161279, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 5], extra: Extra::Accessory(20), stars: 6, start: 959340855, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 5], extra: Extra::Accessory(21), stars: 6, start: 960520431, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 5], extra: Extra::Accessory(22), stars: 6, start: 961700007, faces: 3096, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 5], extra: Extra::Accessory(23), stars: 6, start: 962093199, faces: 3096, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 5], extra: Extra::Accessory(26), stars: 6, start: 962486391, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 5], extra: Extra::Accessory(27), stars: 6, start: 963665967, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 5], extra: Extra::Accessory(28), stars: 6, start: 964845543, faces: 3096, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 5], extra: Extra::Accessory(29), stars: 6, start: 965238735, faces: 9288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 8], extra: Extra::Accessory(11), stars: 5, start: 966418311, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 8], extra: Extra::Accessory(12), stars: 5, start: 966555471, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 8], extra: Extra::Accessory(13), stars: 5, start: 966692631, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 8], extra: Extra::Accessory(14), stars: 5, start: 966738351, faces: 720, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 8], extra: Extra::Accessory(15), stars: 5, start: 966829791, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 8], extra: Extra::Accessory(16), stars: 5, start: 966875511, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 8], extra: Extra::Accessory(17), stars: 5, start: 967012671, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 8], extra: Extra::Accessory(18), stars: 5, start: 967058391, faces: 720, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 8], extra: Extra::Accessory(19), stars: 5, start: 967149831, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 8], extra: Extra::Accessory(20), stars: 5, start: 967286991, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 8], extra: Extra::Accessory(21), stars: 5, start: 967424151, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 8], extra: Extra::Accessory(22), stars: 5, start: 967561311, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 8], extra: Extra::Accessory(23), stars: 5, start: 967607031, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 8], extra: Extra::Accessory(26), stars: 5, start: 967652751, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 8], extra: Extra::Accessory(27), stars: 5, start: 967789911, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 8], extra: Extra::Accessory(28), stars: 5, start: 967927071, faces: 360, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [0, 2, 0, 8], extra: Extra::Accessory(29), stars: 5, start: 967972791, faces: 1080, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [1, 2, 0, 3], extra: Extra::Accessory(11), stars: 6, start: 968109951, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [1, 2, 0, 3], extra: Extra::Accessory(12), stars: 6, start: 968128239, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [1, 2, 0, 3], extra: Extra::Accessory(13), stars: 6, start: 968146527, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [1, 2, 0, 3], extra: Extra::Accessory(14), stars: 6, start: 968152623, faces: 96, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [1, 2, 0, 3], extra: Extra::Accessory(15), stars: 6, start: 968164815, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [1, 2, 0, 3], extra: Extra::Accessory(16), stars: 6, start: 968170911, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [1, 2, 0, 3], extra: Extra::Accessory(17), stars: 6, start: 968189199, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [1, 2, 0, 3], extra: Extra::Accessory(18), stars: 6, start: 968195295, faces: 96, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [1, 2, 0, 3], extra: Extra::Accessory(19), stars: 6, start: 968207487, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [1, 2, 0, 3], extra: Extra::Accessory(20), stars: 6, start: 968225775, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [1, 2, 0, 3], extra: Extra::Accessory(21), stars: 6, start: 968244063, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [1, 2, 0, 3], extra: Extra::Accessory(22), stars: 6, start: 968262351, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [1, 2, 0, 3], extra: Extra::Accessory(23), stars: 6, start: 968268447, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [1, 2, 0, 3], extra: Extra::Accessory(26), stars: 6, start: 968274543, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [1, 2, 0, 3], extra: Extra::Accessory(27), stars: 6, start: 968292831, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [1, 2, 0, 3], extra: Extra::Accessory(28), stars: 6, start: 968311119, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [1, 2, 0, 3], extra: Extra::Accessory(29), stars: 6, start: 968317215, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [2, 2, 0, 3], extra: Extra::Accessory(11), stars: 6, start: 968335503, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [2, 2, 0, 3], extra: Extra::Accessory(12), stars: 6, start: 968344647, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [2, 2, 0, 3], extra: Extra::Accessory(13), stars: 6, start: 968353791, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [2, 2, 0, 3], extra: Extra::Accessory(14), stars: 6, start: 968356839, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [2, 2, 0, 3], extra: Extra::Accessory(15), stars: 6, start: 968362935, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [2, 2, 0, 3], extra: Extra::Accessory(16), stars: 6, start: 968365983, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [2, 2, 0, 3], extra: Extra::Accessory(17), stars: 6, start: 968375127, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [2, 2, 0, 3], extra: Extra::Accessory(18), stars: 6, start: 968378175, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [2, 2, 0, 3], extra: Extra::Accessory(19), stars: 6, start: 968384271, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [2, 2, 0, 3], extra: Extra::Accessory(20), stars: 6, start: 968393415, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [2, 2, 0, 3], extra: Extra::Accessory(21), stars: 6, start: 968402559, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [2, 2, 0, 3], extra: Extra::Accessory(22), stars: 6, start: 968411703, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [2, 2, 0, 3], extra: Extra::Accessory(23), stars: 6, start: 968414751, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [2, 2, 0, 3], extra: Extra::Accessory(26), stars: 6, start: 968417799, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [2, 2, 0, 3], extra: Extra::Accessory(27), stars: 6, start: 968426943, faces: 72, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [2, 2, 0, 3], extra: Extra::Accessory(28), stars: 6, start: 968436087, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, kind: 26, parts: [2, 2, 0, 3], extra: Extra::Accessory(29), stars: 6, start: 968439135, faces: 72, first_pair: 0, pairs: 127, named: 115 },
];

/// Which way a Peek looks in.
pub static POSES: [Part; 4] = [
    Part { name: "Front", chance: 912.2061, stars: 0 },
    Part { name: "Turned", chance: 57.1959, stars: 1 },
    Part { name: "Hanging", chance: 28.598, stars: 1 },
    Part { name: "Stepping in", chance: 2.0, stars: 5 },
];

/// How special the thing is that a Peek wears.
pub static WEAR: [Part; 3] = [
    Part { name: "Nothing", chance: 792.3187, stars: 0 },
    Part { name: "Something small", chance: 166.4969, stars: 1 },
    Part { name: "Something special", chance: 41.1845, stars: 3 },
];

/// The kinds of head.
pub static HEADS: [Part; 4] = [
    Part { name: "Plain hair", chance: 657.5063, stars: 0 },
    Part { name: "Ears or a tuft", chance: 203.5508, stars: 0 },
    Part { name: "Dyed hair", chance: 44.6245, stars: 2 },
    Part { name: "Tape in the hair", chance: 94.3184, stars: 1 },
];

/// The kinds of eyes, and what is around them.
pub static EYES: [Part; 9] = [
    Part { name: "Both open", chance: 768.5009, stars: 0 },
    Part { name: "Wink or twitch", chance: 144.4991, stars: 0 },
    Part { name: "Boom", chance: 0.9, stars: 5 },
    Part { name: "UwU", chance: 10.4074, stars: 2 },
    Part { name: "Tears", chance: 6.703, stars: 3 },
    Part { name: "Cheek sticker", chance: 10.3029, stars: 3 },
    Part { name: "Knitted muffler", chance: 41.7958, stars: 1 },
    Part { name: "Muffler up to the nose", chance: 10.6944, stars: 1 },
    Part { name: "Muffler with a hanging end", chance: 6.1964, stars: 2 },
];

/// The ranks, from the most common to the rarest.
pub static RANKS: [Rank; 5] = [
    Rank { name: "Common", chance: 522.8, room: 3690925 },
    Rank { name: "Uncommon", chance: 333.0, room: 23455975 },
    Rank { name: "Rare", chance: 81.0, room: 424015350 },
    Rank { name: "Epic", chance: 58.2, room: 243343450 },
    Rank { name: "Mythic", chance: 5.0, room: 182435655 },
];

/// A walk goes over all Peeks of one set, kind and range of colours. Every step changes the face and the hair.
pub(crate) static WALKS: [Walk; 27] = [
    Walk { set: 1, kind: 0, first_pair: 0, pairs: 115, pair_step: 96, faces: 32095, face_step: 19836 },
    Walk { set: 1, kind: 1, first_pair: 0, pairs: 115, pair_step: 96, faces: 23556, face_step: 14561 },
    Walk { set: 1, kind: 2, first_pair: 0, pairs: 115, pair_step: 96, faces: 4698, face_step: 2905 },
    Walk { set: 1, kind: 3, first_pair: 0, pairs: 115, pair_step: 96, faces: 132880, face_step: 82127 },
    Walk { set: 1, kind: 4, first_pair: 0, pairs: 115, pair_step: 96, faces: 23805, face_step: 14713 },
    Walk { set: 1, kind: 5, first_pair: 0, pairs: 115, pair_step: 96, faces: 19026, face_step: 11759 },
    Walk { set: 1, kind: 6, first_pair: 0, pairs: 115, pair_step: 96, faces: 640, face_step: 397 },
    Walk { set: 1, kind: 7, first_pair: 0, pairs: 115, pair_step: 96, faces: 2690820, face_step: 1663019 },
    Walk { set: 1, kind: 8, first_pair: 0, pairs: 115, pair_step: 96, faces: 597960, face_step: 369563 },
    Walk { set: 1, kind: 9, first_pair: 0, pairs: 115, pair_step: 96, faces: 119592, face_step: 73913 },
    Walk { set: 1, kind: 10, first_pair: 0, pairs: 115, pair_step: 96, faces: 59796, face_step: 36959 },
    Walk { set: 1, kind: 11, first_pair: 0, pairs: 115, pair_step: 96, faces: 9200, face_step: 5687 },
    Walk { set: 1, kind: 12, first_pair: 0, pairs: 115, pair_step: 96, faces: 84762, face_step: 52387 },
    Walk { set: 1, kind: 13, first_pair: 0, pairs: 115, pair_step: 96, faces: 18720, face_step: 11573 },
    Walk { set: 1, kind: 14, first_pair: 0, pairs: 115, pair_step: 96, faces: 105600, face_step: 65267 },
    Walk { set: 1, kind: 15, first_pair: 0, pairs: 115, pair_step: 96, faces: 33522, face_step: 20719 },
    Walk { set: 1, kind: 16, first_pair: 0, pairs: 115, pair_step: 96, faces: 3132, face_step: 1937 },
    Walk { set: 1, kind: 17, first_pair: 0, pairs: 115, pair_step: 96, faces: 48, face_step: 31 },
    Walk { set: 1, kind: 18, first_pair: 0, pairs: 115, pair_step: 96, faces: 109962, face_step: 67961 },
    Walk { set: 1, kind: 19, first_pair: 0, pairs: 115, pair_step: 96, faces: 111666, face_step: 69013 },
    Walk { set: 1, kind: 20, first_pair: 0, pairs: 115, pair_step: 96, faces: 842268, face_step: 520559 },
    Walk { set: 1, kind: 21, first_pair: 0, pairs: 115, pair_step: 96, faces: 1015432, face_step: 627571 },
    Walk { set: 1, kind: 22, first_pair: 0, pairs: 115, pair_step: 96, faces: 1647, face_step: 1018 },
    Walk { set: 1, kind: 23, first_pair: 0, pairs: 115, pair_step: 96, faces: 2400, face_step: 1483 },
    Walk { set: 1, kind: 24, first_pair: 0, pairs: 115, pair_step: 96, faces: 134976, face_step: 83423 },
    Walk { set: 1, kind: 25, first_pair: 0, pairs: 115, pair_step: 96, faces: 1250016, face_step: 772553 },
    Walk { set: 1, kind: 26, first_pair: 0, pairs: 115, pair_step: 96, faces: 197358, face_step: 121979 },
];
