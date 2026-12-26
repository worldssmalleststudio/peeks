// Written by design/settle.mjs. Do not change it by hand.

use crate::{Accessory, Kind, Part, Rank, Track};

/// Goes in front of every text before hashing.
pub(crate) const SALT: &str = "v408931413:";

/// How many colour pairs there are.
pub(crate) const PAIR_COUNT: u32 = 127;

/// Names only get the pairs before this one: a light face with darker hair. The rest are for choosing.
pub(crate) const LIGHT_PAIRS: u32 = 115;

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
pub(crate) static LOOKS: [&[[u8; 4]]; 3] = [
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
        [6, 0, 1, 1], [6, 0, 1, 3], [6, 0, 1, 4],
    ],
    &[
        [4, 1, 0, 1], [4, 1, 0, 3], [4, 1, 0, 4], [4, 1, 1, 1], [4, 1, 1, 3], [4, 1, 1, 4], [4, 2, 0, 1], [4, 2, 0, 3],
        [4, 2, 0, 4], [4, 2, 1, 1], [4, 2, 1, 3], [4, 2, 1, 4], [5, 1, 0, 1], [5, 1, 0, 3], [5, 1, 0, 4], [5, 1, 1, 1],
        [5, 1, 1, 3], [5, 1, 1, 4], [5, 2, 0, 1], [5, 2, 0, 3], [5, 2, 0, 4], [5, 2, 1, 1], [5, 2, 1, 3], [5, 2, 1, 4],
    ],
    &[
        [7, 2, 0, 0],
    ],
];

/// What a Peek can wear. A letter in the picture is a colour of its own, a dot shows what is below.
pub(crate) static ACCESSORIES: [Accessory; 20] = [
    Accessory {
        name: "bow",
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
        variants: &[&[0, 1], &[2, 3], &[4, 5]],
    },
    Accessory {
        name: "flower",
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
        variants: &[&[0, 6], &[2, 7], &[4, 8]],
    },
    Accessory {
        name: "sprout",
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
        variants: &[&[9, 10], &[11, 12], &[13, 14]],
    },
    Accessory {
        name: "beanie",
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
        variants: &[&[15, 0, 16], &[15, 2, 17], &[15, 4, 18]],
    },
    Accessory {
        name: "headband",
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
        variants: &[&[19, 0], &[20, 2], &[21, 4]],
    },
    Accessory {
        name: "party",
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
        variants: &[&[22, 23, 24, 15], &[22, 23, 25, 15], &[22, 23, 26, 15]],
    },
    Accessory {
        name: "chick",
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
        variants: &[&[22, 23, 27, 28, 29]],
    },
    Accessory {
        name: "star",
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
        variants: &[&[22, 23], &[30, 31], &[32, 33]],
    },
    Accessory {
        name: "crown",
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
        variants: &[&[23, 0, 29], &[23, 2, 29], &[23, 4, 29]],
    },
    Accessory {
        name: "wizard",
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
        variants: &[&[34, 35, 23, 15], &[36, 37, 23, 15], &[38, 39, 23, 15]],
    },
    Accessory {
        name: "halo",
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
        variants: &[&[23]],
    },
    Accessory {
        name: "flames",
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
        variants: &[&[40, 28, 41], &[42, 33, 15]],
    },
    Accessory {
        name: "frog",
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
        variants: &[&[43, 44, 15, 27, 45]],
    },
    Accessory {
        name: "flowers",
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
        variants: &[&[43, 24, 15, 46, 23, 44], &[43, 15, 46, 24, 23, 44], &[43, 46, 24, 15, 23, 44]],
    },
    Accessory {
        name: "propeller",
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
        variants: &[&[47, 48, 49, 23, 25]],
    },
    Accessory {
        name: "cowboy",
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
        variants: &[&[50, 51, 52], &[53, 54, 55]],
    },
    Accessory {
        name: "tophat",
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
        variants: &[&[56, 27, 48], &[56, 27, 25], &[56, 27, 23]],
    },
    Accessory {
        name: "ninja",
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
        variants: &[&[57, 0], &[57, 2], &[57, 4]],
    },
    Accessory {
        name: "shades",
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
        variants: &[&[27, 15, 58]],
    },
    Accessory {
        name: "glasses3d",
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
        variants: &[&[15, 59, 60]],
    },
];

/// The one that covers all but the eyes.
pub(crate) const NINJA: usize = 17;

/// From this one on they are glasses, which go on any head and hide the eyes.
pub(crate) const FIRST_GLASSES: usize = 18;

/// The most colours one picture can have.
pub(crate) const MAX_COLOURS: usize = 11;

/// The colours of accessories.
pub(crate) static TRACKS: [Track; 61] = [
    Track {
        colours: &[0x2f62d6, 0x2fb887, 0x8b6bf0, 0xf0588e, 0xff9a2e, 0xe5492f],
        pairs: b"0000001000011101122130022224422245555455555555555554225445444555445224110004444211111111441545555552222444411114224514401425224",
    },
    Track {
        colours: &[0x284798, 0x287f65, 0x634da9, 0xa54169, 0xaf6c2b, 0x9e372b],
        pairs: b"0000001000011101122130022224422245555455555555555554225445444555445224110004444211111111441545555552222444411114224514401425224",
    },
    Track {
        colours: &[0x2fb887, 0x8b6bf0, 0x2f62d6, 0xff9a2e, 0xf0588e, 0xe5492f],
        pairs: b"0000102001022202220300142224155353111531133333333334551551555300551555220004414522222223002353333135455555522224554325502551004",
    },
    Track {
        colours: &[0x287f65, 0x634da9, 0x284798, 0xaf6c2b, 0xa54169, 0x9e372b],
        pairs: b"0000102001022202220300142224155353111531133333333334551551555300551555220004414522222223002353333135455555522224554325502551004",
    },
    Track {
        colours: &[0x8b6bf0, 0x2fb887, 0x2f62d6, 0xff9a2e, 0xe5492f, 0xf0588e],
        pairs: b"0000100001000000012230123134533450333503355555555154313553051133153135000034454100033002223555055353423555500334134505100511224",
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
        colours: &[0xffffff],
        pairs: b"",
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
        colours: &[0x1b1726],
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
        colours: &[0x5a3538, 0x532528, 0x4b2728, 0x362426, 0x2d1f25, 0x50371b, 0x2b3123, 0x1c2a2f, 0x1c3335, 0x17333c, 0x202c57, 0x252f5c, 0x1c1c31, 0x1f253e, 0x312354, 0x281d3a, 0x50223a, 0x1f1d2b, 0x562943, 0x3a1d30, 0x412146, 0x23224a, 0x1b384a, 0x24382d, 0x2c2c3b, 0x461e39, 0x192635, 0x4a4e62, 0x5a4b5a, 0x4a5357, 0x514b62, 0x5a4d52, 0x5a514a, 0x48535c, 0x5a4b35, 0x5a3f53, 0x5a492f, 0x4c4462],
        pairs: b"001111222223333344444556666777778888899999:::::;;;;<<<<<====>>>>>?????@@@@@AAAAABBBCCCCDDDDEEEEFFFFGGGGHHHHIIIIJJJJKLMNOPQRS0TU",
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
];

/// Every face with the same parts and accessory is one kind. They are in the order of their faces.
pub(crate) static KINDS: [Kind; 218] = [
    Kind::new([0, 0, 0, 0], None, 0, 11193), Kind::new([0, 0, 0, 1], None, 11193, 2952),
    Kind::new([0, 0, 0, 2], None, 14145, 96), Kind::new([0, 0, 1, 0], None, 14241, 3822),
    Kind::new([0, 0, 1, 1], None, 18063, 1008), Kind::new([0, 1, 0, 0], Some(0), 19071, 1638),
    Kind::new([0, 1, 0, 0], Some(1), 20709, 1638), Kind::new([0, 1, 0, 0], Some(2), 22347, 1638),
    Kind::new([0, 1, 0, 0], Some(3), 23985, 1638), Kind::new([0, 1, 0, 0], Some(4), 25623, 1638),
    Kind::new([0, 1, 0, 0], Some(5), 27261, 1638), Kind::new([0, 1, 0, 0], Some(6), 28899, 546),
    Kind::new([0, 1, 0, 0], Some(7), 29445, 1638), Kind::new([0, 1, 0, 1], Some(0), 31083, 432),
    Kind::new([0, 1, 0, 1], Some(1), 31515, 432), Kind::new([0, 1, 0, 1], Some(2), 31947, 432),
    Kind::new([0, 1, 0, 1], Some(3), 32379, 432), Kind::new([0, 1, 0, 1], Some(4), 32811, 432),
    Kind::new([0, 1, 0, 1], Some(5), 33243, 432), Kind::new([0, 1, 0, 1], Some(6), 33675, 144),
    Kind::new([0, 1, 0, 1], Some(7), 33819, 432), Kind::new([0, 1, 0, 2], Some(0), 34251, 18),
    Kind::new([0, 1, 0, 2], Some(1), 34269, 18), Kind::new([0, 1, 0, 2], Some(2), 34287, 18),
    Kind::new([0, 1, 0, 2], Some(3), 34305, 18), Kind::new([0, 1, 0, 2], Some(4), 34323, 18),
    Kind::new([0, 1, 0, 2], Some(5), 34341, 18), Kind::new([0, 1, 0, 2], Some(6), 34359, 6),
    Kind::new([0, 1, 0, 2], Some(7), 34365, 18), Kind::new([0, 2, 0, 0], Some(8), 34383, 1638),
    Kind::new([0, 2, 0, 0], Some(9), 36021, 1638), Kind::new([0, 2, 0, 0], Some(10), 37659, 546),
    Kind::new([0, 2, 0, 0], Some(11), 38205, 1092), Kind::new([0, 2, 0, 0], Some(12), 39297, 546),
    Kind::new([0, 2, 0, 0], Some(13), 39843, 1638), Kind::new([0, 2, 0, 0], Some(14), 41481, 546),
    Kind::new([0, 2, 0, 0], Some(15), 42027, 1092), Kind::new([0, 2, 0, 0], Some(16), 43119, 1638),
    Kind::new([0, 2, 0, 0], Some(18), 44757, 135), Kind::new([0, 2, 0, 0], Some(19), 44892, 135),
    Kind::new([0, 2, 0, 1], Some(8), 45027, 432), Kind::new([0, 2, 0, 1], Some(9), 45459, 432),
    Kind::new([0, 2, 0, 1], Some(10), 45891, 144), Kind::new([0, 2, 0, 1], Some(11), 46035, 288),
    Kind::new([0, 2, 0, 1], Some(12), 46323, 144), Kind::new([0, 2, 0, 1], Some(13), 46467, 432),
    Kind::new([0, 2, 0, 1], Some(14), 46899, 144), Kind::new([0, 2, 0, 1], Some(15), 47043, 288),
    Kind::new([0, 2, 0, 1], Some(16), 47331, 432), Kind::new([0, 2, 0, 1], Some(17), 47763, 12),
    Kind::new([0, 2, 0, 2], Some(8), 47775, 18), Kind::new([0, 2, 0, 2], Some(9), 47793, 18),
    Kind::new([0, 2, 0, 2], Some(10), 47811, 6), Kind::new([0, 2, 0, 2], Some(11), 47817, 12),
    Kind::new([0, 2, 0, 2], Some(12), 47829, 6), Kind::new([0, 2, 0, 2], Some(13), 47835, 18),
    Kind::new([0, 2, 0, 2], Some(14), 47853, 6), Kind::new([0, 2, 0, 2], Some(15), 47859, 12),
    Kind::new([0, 2, 0, 2], Some(16), 47871, 18), Kind::new([0, 2, 1, 0], Some(18), 47889, 126),
    Kind::new([0, 2, 1, 0], Some(19), 48015, 126), Kind::new([1, 0, 1, 0], None, 48141, 7644),
    Kind::new([1, 0, 1, 1], None, 55785, 2016), Kind::new([1, 1, 0, 0], Some(0), 57801, 3276),
    Kind::new([1, 1, 0, 0], Some(1), 61077, 3276), Kind::new([1, 1, 0, 0], Some(2), 64353, 3276),
    Kind::new([1, 1, 0, 0], Some(3), 67629, 3276), Kind::new([1, 1, 0, 0], Some(4), 70905, 3276),
    Kind::new([1, 1, 0, 0], Some(5), 74181, 3276), Kind::new([1, 1, 0, 0], Some(6), 77457, 1092),
    Kind::new([1, 1, 0, 0], Some(7), 78549, 3276), Kind::new([1, 1, 0, 1], Some(0), 81825, 864),
    Kind::new([1, 1, 0, 1], Some(1), 82689, 864), Kind::new([1, 1, 0, 1], Some(2), 83553, 864),
    Kind::new([1, 1, 0, 1], Some(3), 84417, 864), Kind::new([1, 1, 0, 1], Some(4), 85281, 864),
    Kind::new([1, 1, 0, 1], Some(5), 86145, 864), Kind::new([1, 1, 0, 1], Some(6), 87009, 288),
    Kind::new([1, 1, 0, 1], Some(7), 87297, 864), Kind::new([1, 1, 0, 2], Some(0), 88161, 36),
    Kind::new([1, 1, 0, 2], Some(1), 88197, 36), Kind::new([1, 1, 0, 2], Some(2), 88233, 36),
    Kind::new([1, 1, 0, 2], Some(3), 88269, 36), Kind::new([1, 1, 0, 2], Some(4), 88305, 36),
    Kind::new([1, 1, 0, 2], Some(5), 88341, 36), Kind::new([1, 1, 0, 2], Some(6), 88377, 12),
    Kind::new([1, 1, 0, 2], Some(7), 88389, 36), Kind::new([1, 2, 0, 0], Some(8), 88425, 3276),
    Kind::new([1, 2, 0, 0], Some(9), 91701, 3276), Kind::new([1, 2, 0, 0], Some(10), 94977, 1092),
    Kind::new([1, 2, 0, 0], Some(11), 96069, 2184), Kind::new([1, 2, 0, 0], Some(12), 98253, 1092),
    Kind::new([1, 2, 0, 0], Some(13), 99345, 3276), Kind::new([1, 2, 0, 0], Some(14), 102621, 1092),
    Kind::new([1, 2, 0, 0], Some(15), 103713, 2184), Kind::new([1, 2, 0, 0], Some(16), 105897, 3276),
    Kind::new([1, 2, 0, 0], Some(18), 109173, 270), Kind::new([1, 2, 0, 0], Some(19), 109443, 270),
    Kind::new([1, 2, 0, 1], Some(8), 109713, 864), Kind::new([1, 2, 0, 1], Some(9), 110577, 864),
    Kind::new([1, 2, 0, 1], Some(10), 111441, 288), Kind::new([1, 2, 0, 1], Some(11), 111729, 576),
    Kind::new([1, 2, 0, 1], Some(12), 112305, 288), Kind::new([1, 2, 0, 1], Some(13), 112593, 864),
    Kind::new([1, 2, 0, 1], Some(14), 113457, 288), Kind::new([1, 2, 0, 1], Some(15), 113745, 576),
    Kind::new([1, 2, 0, 1], Some(16), 114321, 864), Kind::new([1, 2, 0, 1], Some(17), 115185, 24),
    Kind::new([1, 2, 0, 2], Some(8), 115209, 36), Kind::new([1, 2, 0, 2], Some(9), 115245, 36),
    Kind::new([1, 2, 0, 2], Some(10), 115281, 12), Kind::new([1, 2, 0, 2], Some(11), 115293, 24),
    Kind::new([1, 2, 0, 2], Some(12), 115317, 12), Kind::new([1, 2, 0, 2], Some(13), 115329, 36),
    Kind::new([1, 2, 0, 2], Some(14), 115365, 12), Kind::new([1, 2, 0, 2], Some(15), 115377, 24),
    Kind::new([1, 2, 0, 2], Some(16), 115401, 36), Kind::new([1, 2, 1, 0], Some(18), 115437, 252),
    Kind::new([1, 2, 1, 0], Some(19), 115689, 252), Kind::new([2, 0, 1, 0], None, 115941, 3822),
    Kind::new([2, 0, 1, 1], None, 119763, 1008), Kind::new([2, 1, 0, 0], Some(0), 120771, 1638),
    Kind::new([2, 1, 0, 0], Some(1), 122409, 1638), Kind::new([2, 1, 0, 0], Some(2), 124047, 1638),
    Kind::new([2, 1, 0, 0], Some(3), 125685, 1638), Kind::new([2, 1, 0, 0], Some(4), 127323, 1638),
    Kind::new([2, 1, 0, 0], Some(5), 128961, 1638), Kind::new([2, 1, 0, 0], Some(6), 130599, 546),
    Kind::new([2, 1, 0, 0], Some(7), 131145, 1638), Kind::new([2, 1, 0, 1], Some(0), 132783, 432),
    Kind::new([2, 1, 0, 1], Some(1), 133215, 432), Kind::new([2, 1, 0, 1], Some(2), 133647, 432),
    Kind::new([2, 1, 0, 1], Some(3), 134079, 432), Kind::new([2, 1, 0, 1], Some(4), 134511, 432),
    Kind::new([2, 1, 0, 1], Some(5), 134943, 432), Kind::new([2, 1, 0, 1], Some(6), 135375, 144),
    Kind::new([2, 1, 0, 1], Some(7), 135519, 432), Kind::new([2, 1, 0, 2], Some(0), 135951, 18),
    Kind::new([2, 1, 0, 2], Some(1), 135969, 18), Kind::new([2, 1, 0, 2], Some(2), 135987, 18),
    Kind::new([2, 1, 0, 2], Some(3), 136005, 18), Kind::new([2, 1, 0, 2], Some(4), 136023, 18),
    Kind::new([2, 1, 0, 2], Some(5), 136041, 18), Kind::new([2, 1, 0, 2], Some(6), 136059, 6),
    Kind::new([2, 1, 0, 2], Some(7), 136065, 18), Kind::new([2, 2, 0, 0], Some(8), 136083, 1638),
    Kind::new([2, 2, 0, 0], Some(9), 137721, 1638), Kind::new([2, 2, 0, 0], Some(10), 139359, 546),
    Kind::new([2, 2, 0, 0], Some(11), 139905, 1092), Kind::new([2, 2, 0, 0], Some(12), 140997, 546),
    Kind::new([2, 2, 0, 0], Some(13), 141543, 1638), Kind::new([2, 2, 0, 0], Some(14), 143181, 546),
    Kind::new([2, 2, 0, 0], Some(15), 143727, 1092), Kind::new([2, 2, 0, 0], Some(16), 144819, 1638),
    Kind::new([2, 2, 0, 0], Some(18), 146457, 135), Kind::new([2, 2, 0, 0], Some(19), 146592, 135),
    Kind::new([2, 2, 0, 1], Some(8), 146727, 432), Kind::new([2, 2, 0, 1], Some(9), 147159, 432),
    Kind::new([2, 2, 0, 1], Some(10), 147591, 144), Kind::new([2, 2, 0, 1], Some(11), 147735, 288),
    Kind::new([2, 2, 0, 1], Some(12), 148023, 144), Kind::new([2, 2, 0, 1], Some(13), 148167, 432),
    Kind::new([2, 2, 0, 1], Some(14), 148599, 144), Kind::new([2, 2, 0, 1], Some(15), 148743, 288),
    Kind::new([2, 2, 0, 1], Some(16), 149031, 432), Kind::new([2, 2, 0, 1], Some(17), 149463, 12),
    Kind::new([2, 2, 0, 2], Some(8), 149475, 18), Kind::new([2, 2, 0, 2], Some(9), 149493, 18),
    Kind::new([2, 2, 0, 2], Some(10), 149511, 6), Kind::new([2, 2, 0, 2], Some(11), 149517, 12),
    Kind::new([2, 2, 0, 2], Some(12), 149529, 6), Kind::new([2, 2, 0, 2], Some(13), 149535, 18),
    Kind::new([2, 2, 0, 2], Some(14), 149553, 6), Kind::new([2, 2, 0, 2], Some(15), 149559, 12),
    Kind::new([2, 2, 0, 2], Some(16), 149571, 18), Kind::new([2, 2, 1, 0], Some(18), 149589, 126),
    Kind::new([2, 2, 1, 0], Some(19), 149715, 126), Kind::new([3, 0, 0, 0], None, 149841, 432),
    Kind::new([3, 0, 0, 1], None, 150273, 288), Kind::new([3, 0, 1, 0], None, 150561, 1008),
    Kind::new([3, 0, 1, 1], None, 151569, 672), Kind::new([3, 1, 0, 0], Some(0), 152241, 3528),
    Kind::new([3, 1, 0, 0], Some(1), 155769, 3528), Kind::new([3, 1, 0, 0], Some(2), 159297, 3528),
    Kind::new([3, 1, 0, 0], Some(3), 162825, 3528), Kind::new([3, 1, 0, 0], Some(4), 166353, 3528),
    Kind::new([3, 1, 0, 0], Some(5), 169881, 3528), Kind::new([3, 1, 0, 0], Some(6), 173409, 1176),
    Kind::new([3, 1, 0, 0], Some(7), 174585, 3528), Kind::new([3, 1, 0, 1], Some(0), 178113, 1728),
    Kind::new([3, 1, 0, 1], Some(1), 179841, 1728), Kind::new([3, 1, 0, 1], Some(2), 181569, 1728),
    Kind::new([3, 1, 0, 1], Some(3), 183297, 1728), Kind::new([3, 1, 0, 1], Some(4), 185025, 1728),
    Kind::new([3, 1, 0, 1], Some(5), 186753, 1728), Kind::new([3, 1, 0, 1], Some(6), 188481, 576),
    Kind::new([3, 1, 0, 1], Some(7), 189057, 1728), Kind::new([3, 2, 0, 0], Some(8), 190785, 3528),
    Kind::new([3, 2, 0, 0], Some(9), 194313, 3528), Kind::new([3, 2, 0, 0], Some(10), 197841, 1176),
    Kind::new([3, 2, 0, 0], Some(11), 199017, 2352), Kind::new([3, 2, 0, 0], Some(12), 201369, 1176),
    Kind::new([3, 2, 0, 0], Some(13), 202545, 3528), Kind::new([3, 2, 0, 0], Some(14), 206073, 1176),
    Kind::new([3, 2, 0, 0], Some(15), 207249, 2352), Kind::new([3, 2, 0, 0], Some(16), 209601, 3528),
    Kind::new([3, 2, 0, 0], Some(18), 213129, 108), Kind::new([3, 2, 0, 1], Some(8), 213237, 1728),
    Kind::new([3, 2, 0, 1], Some(9), 214965, 1728), Kind::new([3, 2, 0, 1], Some(10), 216693, 576),
    Kind::new([3, 2, 0, 1], Some(11), 217269, 1152), Kind::new([3, 2, 0, 1], Some(12), 218421, 576),
    Kind::new([3, 2, 0, 1], Some(13), 218997, 1728), Kind::new([3, 2, 0, 1], Some(14), 220725, 576),
    Kind::new([3, 2, 0, 1], Some(15), 221301, 1152), Kind::new([3, 2, 0, 1], Some(16), 222453, 1728),
    Kind::new([3, 2, 0, 1], Some(17), 224181, 48), Kind::new([3, 2, 1, 0], Some(18), 224229, 252),
];

/// The faces of all kinds. A number is `pair * FACES + face`.
pub(crate) const FACES: u32 = 224481;

/// Which way a Peek looks in.
pub static POSES: [Part; 4] = [
    Part { name: "Front", chance: 906, stars: 0 },
    Part { name: "Turned", chance: 45, stars: 1 },
    Part { name: "Hanging", chance: 45, stars: 1 },
    Part { name: "Stepping in", chance: 4, stars: 5 },
];

/// How special the thing is that a Peek wears.
pub static WEAR: [Part; 3] = [
    Part { name: "Nothing", chance: 845, stars: 0 },
    Part { name: "Something small", chance: 120, stars: 1 },
    Part { name: "Something special", chance: 35, stars: 3 },
];

/// The kinds of head.
pub static HEADS: [Part; 2] = [
    Part { name: "Plain hair", chance: 840, stars: 0 },
    Part { name: "Ears or a tuft", chance: 160, stars: 1 },
];

/// The kinds of eyes.
pub static EYES: [Part; 3] = [
    Part { name: "Both open", chance: 899, stars: 0 },
    Part { name: "Wink or twitch", chance: 100, stars: 1 },
    Part { name: "Boom", chance: 1, stars: 5 },
];

/// The ranks, from the most common to the rarest.
pub static RANKS: [Rank; 5] = [
    Rank { name: "Common", chance: 578.1278412, room: 1287195 },
    Rank { name: "Uncommon", chance: 272.28924, room: 2160390 },
    Rank { name: "Rare", chance: 101.27532, room: 5942970 },
    Rank { name: "Epic", chance: 42.7471176, room: 6681960 },
    Rank { name: "Mythic", chance: 5.5604812, room: 9742800 },
];

/// How far to go over the light pairs for the next free Peek. The hair always gets another colour.
pub(crate) const PAIR_STEP: u32 = 96;

/// How far to go over the faces of each rank. It shares no factor with their number, so none is skipped.
pub(crate) static FACE_STEPS: [u32; 5] = [6919, 11611, 31939, 35911, 52361];

/// How many of every 10,000 ids that count up get each rank.
pub(crate) static QUOTAS: [u32; 5] = [5781, 2723, 1013, 427, 56];
