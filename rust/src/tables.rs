// Written by design/settle.mjs. Do not change it by hand.

use crate::{Accessory, Block, Extra, Part, Rank, Track, Walk};

/// The starting number. It goes in front of every text before hashing.
pub(crate) const SALT: &str = "v408931413:";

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
];

/// What a Peek can wear. A letter in the picture is a colour of its own, a dot shows what is below.
pub(crate) static ACCESSORIES: [Accessory; 24] = [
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
        variants: &[&[0, 1, 2]],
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
        variants: &[&[1, 3, 4]],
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
        variants: &[&[5, 6], &[5, 7], &[5, 8]],
    },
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
        variants: &[&[6, 9], &[7, 10], &[8, 11]],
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
        variants: &[&[6, 12], &[7, 13], &[8, 14]],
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
        variants: &[&[15, 16], &[17, 18], &[19, 20]],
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
        variants: &[&[1, 6, 21], &[1, 7, 22], &[1, 8, 23]],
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
        variants: &[&[24, 6], &[25, 7], &[26, 8]],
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
        variants: &[&[27, 28, 29, 1], &[27, 28, 30, 1], &[27, 28, 31, 1]],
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
        variants: &[&[27, 28, 0, 32, 33]],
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
        variants: &[&[27, 28], &[34, 35], &[36, 37]],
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
        variants: &[&[28, 6, 33], &[28, 7, 33], &[28, 8, 33]],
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
        variants: &[&[38, 39, 28, 1], &[40, 41, 28, 1], &[42, 43, 28, 1]],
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
        variants: &[&[28]],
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
        variants: &[&[44, 32, 45], &[46, 37, 1]],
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
        variants: &[&[47, 48, 1, 0, 49]],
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
        variants: &[&[47, 29, 1, 50, 28, 48], &[47, 1, 50, 29, 28, 48], &[47, 50, 29, 1, 28, 48]],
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
        variants: &[&[51, 52, 53, 28, 30]],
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
        variants: &[&[54, 55, 56], &[57, 58, 59]],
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
        variants: &[&[60, 0, 52], &[60, 0, 30], &[60, 0, 28]],
    },
    Accessory {
        name: "cooking pot",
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
];

/// The one that covers all but the eyes.
pub(crate) const NINJA: usize = 2;

/// The ones before this are glasses, which go on any head and hide the eyes.
pub(crate) const GLASSES: usize = 2;

/// The most colours one picture can have.
pub(crate) const MAX_COLOURS: usize = 11;

/// The colours of accessories.
pub(crate) static TRACKS: [Track; 75] = [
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
];

/// How many sets of designs there are.
pub(crate) const NEWEST_SET: u32 = 1;

/// How many different Peeks there are.
pub(crate) const COUNT: u32 = 42031539;

/// For each set, the chances of every pose, wear, head and eyes, out of 1,000.
pub(crate) static CHANCES: [[&[u32]; 4]; 1] = [
    [&[906, 45, 45, 4], &[845, 120, 35], &[840, 160], &[899, 100, 1]],
];

/// A block is one drawing in a range of colour pairs. They are in the order of their numbers.
pub(crate) static BLOCKS: [Block; 263] = [
    Block { set: 1, parts: [0, 0, 0, 0], extra: Extra::Nothing, weight: 8, stars: 0, start: 0, faces: 11193, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 0, 0, 0], extra: Extra::CatMouth, weight: 2, stars: 0, start: 1421511, faces: 2988, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 0, 0, 1], extra: Extra::Nothing, weight: 8, stars: 1, start: 1800987, faces: 2952, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 0, 0, 2], extra: Extra::Nothing, weight: 8, stars: 5, start: 2175891, faces: 96, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 0, 1, 0], extra: Extra::Nothing, weight: 8, stars: 1, start: 2188083, faces: 5334, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 0, 1, 1], extra: Extra::Nothing, weight: 8, stars: 2, start: 2865501, faces: 1008, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(3), weight: 2, stars: 1, start: 2993517, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(4), weight: 2, stars: 1, start: 3283839, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(5), weight: 2, stars: 1, start: 3574161, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(6), weight: 2, stars: 1, start: 3864483, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(7), weight: 2, stars: 1, start: 4154805, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(8), weight: 2, stars: 1, start: 4445127, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(9), weight: 2, stars: 1, start: 4735449, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 0], extra: Extra::Accessory(10), weight: 2, stars: 1, start: 4832223, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(3), weight: 2, stars: 2, start: 5122545, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(4), weight: 2, stars: 2, start: 5177409, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(5), weight: 2, stars: 2, start: 5232273, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(6), weight: 2, stars: 2, start: 5287137, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(7), weight: 2, stars: 2, start: 5342001, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(8), weight: 2, stars: 2, start: 5396865, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(9), weight: 2, stars: 2, start: 5451729, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 1], extra: Extra::Accessory(10), weight: 2, stars: 2, start: 5470017, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 2], extra: Extra::Accessory(3), weight: 2, stars: 6, start: 5524881, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 2], extra: Extra::Accessory(4), weight: 2, stars: 6, start: 5527167, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 2], extra: Extra::Accessory(5), weight: 2, stars: 6, start: 5529453, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 2], extra: Extra::Accessory(6), weight: 2, stars: 6, start: 5531739, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 2], extra: Extra::Accessory(7), weight: 2, stars: 6, start: 5534025, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 2], extra: Extra::Accessory(8), weight: 2, stars: 6, start: 5536311, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 2], extra: Extra::Accessory(9), weight: 2, stars: 6, start: 5538597, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 1, 0, 2], extra: Extra::Accessory(10), weight: 2, stars: 6, start: 5539359, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(11), weight: 2, stars: 3, start: 5541645, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(12), weight: 2, stars: 3, start: 5831967, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(13), weight: 2, stars: 3, start: 6122289, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(14), weight: 2, stars: 3, start: 6219063, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(15), weight: 2, stars: 3, start: 6412611, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(16), weight: 2, stars: 3, start: 6509385, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(17), weight: 2, stars: 3, start: 6799707, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(18), weight: 2, stars: 3, start: 6896481, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(19), weight: 2, stars: 3, start: 7090029, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(20), weight: 2, stars: 3, start: 7380351, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(21), weight: 2, stars: 3, start: 7670673, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(22), weight: 1, stars: 3, start: 7960995, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(23), weight: 1, stars: 3, start: 8057769, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(0), weight: 2, stars: 3, start: 8154543, faces: 135, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 0], extra: Extra::Accessory(1), weight: 2, stars: 3, start: 8171688, faces: 135, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(11), weight: 2, stars: 4, start: 8188833, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(12), weight: 2, stars: 4, start: 8243697, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(13), weight: 2, stars: 4, start: 8298561, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(14), weight: 2, stars: 4, start: 8316849, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(15), weight: 2, stars: 4, start: 8353425, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(16), weight: 2, stars: 4, start: 8371713, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(17), weight: 2, stars: 4, start: 8426577, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(18), weight: 2, stars: 4, start: 8444865, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(19), weight: 2, stars: 4, start: 8481441, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(20), weight: 2, stars: 4, start: 8536305, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(21), weight: 2, stars: 4, start: 8591169, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(22), weight: 1, stars: 4, start: 8646033, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(23), weight: 1, stars: 4, start: 8664321, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 1], extra: Extra::Accessory(2), weight: 2, stars: 4, start: 8682609, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(11), weight: 2, stars: 8, start: 8684133, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(12), weight: 2, stars: 8, start: 8686419, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(13), weight: 2, stars: 8, start: 8688705, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(14), weight: 2, stars: 8, start: 8689467, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(15), weight: 2, stars: 8, start: 8690991, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(16), weight: 2, stars: 8, start: 8691753, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(17), weight: 2, stars: 8, start: 8694039, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(18), weight: 2, stars: 8, start: 8694801, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(19), weight: 2, stars: 8, start: 8696325, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(20), weight: 2, stars: 8, start: 8698611, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(21), weight: 2, stars: 8, start: 8700897, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(22), weight: 1, stars: 8, start: 8703183, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 0, 2], extra: Extra::Accessory(23), weight: 1, stars: 8, start: 8703945, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 1, 0], extra: Extra::Accessory(0), weight: 2, stars: 4, start: 8704707, faces: 126, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [0, 2, 1, 0], extra: Extra::Accessory(1), weight: 2, stars: 4, start: 8720709, faces: 126, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 0, 1, 0], extra: Extra::Nothing, weight: 8, stars: 2, start: 8736711, faces: 10668, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 0, 1, 1], extra: Extra::Nothing, weight: 8, stars: 3, start: 10091547, faces: 2016, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 0], extra: Extra::Accessory(3), weight: 2, stars: 2, start: 10347579, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 0], extra: Extra::Accessory(4), weight: 2, stars: 2, start: 10928223, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 0], extra: Extra::Accessory(5), weight: 2, stars: 2, start: 11508867, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 0], extra: Extra::Accessory(6), weight: 2, stars: 2, start: 12089511, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 0], extra: Extra::Accessory(7), weight: 2, stars: 2, start: 12670155, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 0], extra: Extra::Accessory(8), weight: 2, stars: 2, start: 13250799, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 0], extra: Extra::Accessory(9), weight: 2, stars: 2, start: 13831443, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 0], extra: Extra::Accessory(10), weight: 2, stars: 2, start: 14024991, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 1], extra: Extra::Accessory(3), weight: 2, stars: 3, start: 14605635, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 1], extra: Extra::Accessory(4), weight: 2, stars: 3, start: 14715363, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 1], extra: Extra::Accessory(5), weight: 2, stars: 3, start: 14825091, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 1], extra: Extra::Accessory(6), weight: 2, stars: 3, start: 14934819, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 1], extra: Extra::Accessory(7), weight: 2, stars: 3, start: 15044547, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 1], extra: Extra::Accessory(8), weight: 2, stars: 3, start: 15154275, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 1], extra: Extra::Accessory(9), weight: 2, stars: 3, start: 15264003, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 1], extra: Extra::Accessory(10), weight: 2, stars: 3, start: 15300579, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 2], extra: Extra::Accessory(3), weight: 2, stars: 7, start: 15410307, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 2], extra: Extra::Accessory(4), weight: 2, stars: 7, start: 15414879, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 2], extra: Extra::Accessory(5), weight: 2, stars: 7, start: 15419451, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 2], extra: Extra::Accessory(6), weight: 2, stars: 7, start: 15424023, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 2], extra: Extra::Accessory(7), weight: 2, stars: 7, start: 15428595, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 2], extra: Extra::Accessory(8), weight: 2, stars: 7, start: 15433167, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 2], extra: Extra::Accessory(9), weight: 2, stars: 7, start: 15437739, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 1, 0, 2], extra: Extra::Accessory(10), weight: 2, stars: 7, start: 15439263, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(11), weight: 2, stars: 4, start: 15443835, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(12), weight: 2, stars: 4, start: 16024479, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(13), weight: 2, stars: 4, start: 16605123, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(14), weight: 2, stars: 4, start: 16798671, faces: 3048, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(15), weight: 2, stars: 4, start: 17185767, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(16), weight: 2, stars: 4, start: 17379315, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(17), weight: 2, stars: 4, start: 17959959, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(18), weight: 2, stars: 4, start: 18153507, faces: 3048, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(19), weight: 2, stars: 4, start: 18540603, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(20), weight: 2, stars: 4, start: 19121247, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(21), weight: 2, stars: 4, start: 19701891, faces: 4572, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(22), weight: 1, stars: 4, start: 20282535, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(23), weight: 1, stars: 4, start: 20476083, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(0), weight: 2, stars: 4, start: 20669631, faces: 270, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 0], extra: Extra::Accessory(1), weight: 2, stars: 4, start: 20703921, faces: 270, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(11), weight: 2, stars: 5, start: 20738211, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(12), weight: 2, stars: 5, start: 20847939, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(13), weight: 2, stars: 5, start: 20957667, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(14), weight: 2, stars: 5, start: 20994243, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(15), weight: 2, stars: 5, start: 21067395, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(16), weight: 2, stars: 5, start: 21103971, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(17), weight: 2, stars: 5, start: 21213699, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(18), weight: 2, stars: 5, start: 21250275, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(19), weight: 2, stars: 5, start: 21323427, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(20), weight: 2, stars: 5, start: 21433155, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(21), weight: 2, stars: 5, start: 21542883, faces: 864, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(22), weight: 1, stars: 5, start: 21652611, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(23), weight: 1, stars: 5, start: 21689187, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 1], extra: Extra::Accessory(2), weight: 2, stars: 5, start: 21725763, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(11), weight: 2, stars: 9, start: 21728811, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(12), weight: 2, stars: 9, start: 21733383, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(13), weight: 2, stars: 9, start: 21737955, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(14), weight: 2, stars: 9, start: 21739479, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(15), weight: 2, stars: 9, start: 21742527, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(16), weight: 2, stars: 9, start: 21744051, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(17), weight: 2, stars: 9, start: 21748623, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(18), weight: 2, stars: 9, start: 21750147, faces: 24, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(19), weight: 2, stars: 9, start: 21753195, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(20), weight: 2, stars: 9, start: 21757767, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(21), weight: 2, stars: 9, start: 21762339, faces: 36, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(22), weight: 1, stars: 9, start: 21766911, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 0, 2], extra: Extra::Accessory(23), weight: 1, stars: 9, start: 21768435, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 1, 0], extra: Extra::Accessory(0), weight: 2, stars: 5, start: 21769959, faces: 252, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [1, 2, 1, 0], extra: Extra::Accessory(1), weight: 2, stars: 5, start: 21801963, faces: 252, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 0, 1, 0], extra: Extra::Nothing, weight: 8, stars: 2, start: 21833967, faces: 5334, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 0, 1, 1], extra: Extra::Nothing, weight: 8, stars: 3, start: 22511385, faces: 1008, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 0], extra: Extra::Accessory(3), weight: 2, stars: 2, start: 22639401, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 0], extra: Extra::Accessory(4), weight: 2, stars: 2, start: 22929723, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 0], extra: Extra::Accessory(5), weight: 2, stars: 2, start: 23220045, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 0], extra: Extra::Accessory(6), weight: 2, stars: 2, start: 23510367, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 0], extra: Extra::Accessory(7), weight: 2, stars: 2, start: 23800689, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 0], extra: Extra::Accessory(8), weight: 2, stars: 2, start: 24091011, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 0], extra: Extra::Accessory(9), weight: 2, stars: 2, start: 24381333, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 0], extra: Extra::Accessory(10), weight: 2, stars: 2, start: 24478107, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 1], extra: Extra::Accessory(3), weight: 2, stars: 3, start: 24768429, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 1], extra: Extra::Accessory(4), weight: 2, stars: 3, start: 24823293, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 1], extra: Extra::Accessory(5), weight: 2, stars: 3, start: 24878157, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 1], extra: Extra::Accessory(6), weight: 2, stars: 3, start: 24933021, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 1], extra: Extra::Accessory(7), weight: 2, stars: 3, start: 24987885, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 1], extra: Extra::Accessory(8), weight: 2, stars: 3, start: 25042749, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 1], extra: Extra::Accessory(9), weight: 2, stars: 3, start: 25097613, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 1], extra: Extra::Accessory(10), weight: 2, stars: 3, start: 25115901, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 2], extra: Extra::Accessory(3), weight: 2, stars: 7, start: 25170765, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 2], extra: Extra::Accessory(4), weight: 2, stars: 7, start: 25173051, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 2], extra: Extra::Accessory(5), weight: 2, stars: 7, start: 25175337, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 2], extra: Extra::Accessory(6), weight: 2, stars: 7, start: 25177623, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 2], extra: Extra::Accessory(7), weight: 2, stars: 7, start: 25179909, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 2], extra: Extra::Accessory(8), weight: 2, stars: 7, start: 25182195, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 2], extra: Extra::Accessory(9), weight: 2, stars: 7, start: 25184481, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 1, 0, 2], extra: Extra::Accessory(10), weight: 2, stars: 7, start: 25185243, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(11), weight: 2, stars: 4, start: 25187529, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(12), weight: 2, stars: 4, start: 25477851, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(13), weight: 2, stars: 4, start: 25768173, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(14), weight: 2, stars: 4, start: 25864947, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(15), weight: 2, stars: 4, start: 26058495, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(16), weight: 2, stars: 4, start: 26155269, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(17), weight: 2, stars: 4, start: 26445591, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(18), weight: 2, stars: 4, start: 26542365, faces: 1524, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(19), weight: 2, stars: 4, start: 26735913, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(20), weight: 2, stars: 4, start: 27026235, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(21), weight: 2, stars: 4, start: 27316557, faces: 2286, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(22), weight: 1, stars: 4, start: 27606879, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(23), weight: 1, stars: 4, start: 27703653, faces: 762, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(0), weight: 2, stars: 4, start: 27800427, faces: 135, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 0], extra: Extra::Accessory(1), weight: 2, stars: 4, start: 27817572, faces: 135, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(11), weight: 2, stars: 5, start: 27834717, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(12), weight: 2, stars: 5, start: 27889581, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(13), weight: 2, stars: 5, start: 27944445, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(14), weight: 2, stars: 5, start: 27962733, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(15), weight: 2, stars: 5, start: 27999309, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(16), weight: 2, stars: 5, start: 28017597, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(17), weight: 2, stars: 5, start: 28072461, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(18), weight: 2, stars: 5, start: 28090749, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(19), weight: 2, stars: 5, start: 28127325, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(20), weight: 2, stars: 5, start: 28182189, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(21), weight: 2, stars: 5, start: 28237053, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(22), weight: 1, stars: 5, start: 28291917, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(23), weight: 1, stars: 5, start: 28310205, faces: 144, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 1], extra: Extra::Accessory(2), weight: 2, stars: 5, start: 28328493, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(11), weight: 2, stars: 9, start: 28330017, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(12), weight: 2, stars: 9, start: 28332303, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(13), weight: 2, stars: 9, start: 28334589, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(14), weight: 2, stars: 9, start: 28335351, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(15), weight: 2, stars: 9, start: 28336875, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(16), weight: 2, stars: 9, start: 28337637, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(17), weight: 2, stars: 9, start: 28339923, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(18), weight: 2, stars: 9, start: 28340685, faces: 12, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(19), weight: 2, stars: 9, start: 28342209, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(20), weight: 2, stars: 9, start: 28344495, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(21), weight: 2, stars: 9, start: 28346781, faces: 18, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(22), weight: 1, stars: 9, start: 28349067, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 0, 2], extra: Extra::Accessory(23), weight: 1, stars: 9, start: 28349829, faces: 6, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 1, 0], extra: Extra::Accessory(0), weight: 2, stars: 5, start: 28350591, faces: 126, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [2, 2, 1, 0], extra: Extra::Accessory(1), weight: 2, stars: 5, start: 28366593, faces: 126, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 0, 0, 0], extra: Extra::Nothing, weight: 2, stars: 5, start: 28382595, faces: 432, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 0, 0, 1], extra: Extra::Nothing, weight: 2, stars: 6, start: 28437459, faces: 288, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 0, 1, 0], extra: Extra::Nothing, weight: 2, stars: 6, start: 28474035, faces: 1008, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 0, 1, 1], extra: Extra::Nothing, weight: 2, stars: 7, start: 28602051, faces: 672, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 0], extra: Extra::Accessory(3), weight: 2, stars: 6, start: 28687395, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 0], extra: Extra::Accessory(4), weight: 2, stars: 6, start: 29281755, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 0], extra: Extra::Accessory(5), weight: 2, stars: 6, start: 29876115, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 0], extra: Extra::Accessory(6), weight: 2, stars: 6, start: 30470475, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 0], extra: Extra::Accessory(7), weight: 2, stars: 6, start: 31064835, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 0], extra: Extra::Accessory(8), weight: 2, stars: 6, start: 31659195, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 0], extra: Extra::Accessory(9), weight: 2, stars: 6, start: 32253555, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 0], extra: Extra::Accessory(10), weight: 2, stars: 6, start: 32451675, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 1], extra: Extra::Accessory(3), weight: 2, stars: 7, start: 33046035, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 1], extra: Extra::Accessory(4), weight: 2, stars: 7, start: 33265491, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 1], extra: Extra::Accessory(5), weight: 2, stars: 7, start: 33484947, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 1], extra: Extra::Accessory(6), weight: 2, stars: 7, start: 33704403, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 1], extra: Extra::Accessory(7), weight: 2, stars: 7, start: 33923859, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 1], extra: Extra::Accessory(8), weight: 2, stars: 7, start: 34143315, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 1], extra: Extra::Accessory(9), weight: 2, stars: 7, start: 34362771, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 1, 0, 1], extra: Extra::Accessory(10), weight: 2, stars: 7, start: 34435923, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(11), weight: 2, stars: 8, start: 34655379, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(12), weight: 2, stars: 8, start: 35249739, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(13), weight: 2, stars: 8, start: 35844099, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(14), weight: 2, stars: 8, start: 36042219, faces: 3120, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(15), weight: 2, stars: 8, start: 36438459, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(16), weight: 2, stars: 8, start: 36636579, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(17), weight: 2, stars: 8, start: 37230939, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(18), weight: 2, stars: 8, start: 37429059, faces: 3120, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(19), weight: 2, stars: 8, start: 37825299, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(20), weight: 2, stars: 8, start: 38419659, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(21), weight: 2, stars: 8, start: 39014019, faces: 4680, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(22), weight: 1, stars: 8, start: 39608379, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(23), weight: 1, stars: 8, start: 39806499, faces: 1560, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 0], extra: Extra::Accessory(0), weight: 2, stars: 8, start: 40004619, faces: 108, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(11), weight: 2, stars: 9, start: 40018335, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(12), weight: 2, stars: 9, start: 40237791, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(13), weight: 2, stars: 9, start: 40457247, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(14), weight: 2, stars: 9, start: 40530399, faces: 1152, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(15), weight: 2, stars: 9, start: 40676703, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(16), weight: 2, stars: 9, start: 40749855, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(17), weight: 2, stars: 9, start: 40969311, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(18), weight: 2, stars: 9, start: 41042463, faces: 1152, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(19), weight: 2, stars: 9, start: 41188767, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(20), weight: 2, stars: 9, start: 41408223, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(21), weight: 2, stars: 9, start: 41627679, faces: 1728, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(22), weight: 1, stars: 9, start: 41847135, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(23), weight: 1, stars: 9, start: 41920287, faces: 576, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 0, 1], extra: Extra::Accessory(2), weight: 2, stars: 9, start: 41993439, faces: 48, first_pair: 0, pairs: 127, named: 115 },
    Block { set: 1, parts: [3, 2, 1, 0], extra: Extra::Accessory(0), weight: 2, stars: 9, start: 41999535, faces: 252, first_pair: 0, pairs: 127, named: 115 },
];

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
    Rank { name: "Common", chance: 578.1278412, room: 1630815 },
    Rank { name: "Uncommon", chance: 272.28924, room: 2880750 },
    Rank { name: "Rare", chance: 101.27532, room: 8104050 },
    Rank { name: "Epic", chance: 42.7471176, room: 11506440 },
    Rank { name: "Mythic", chance: 5.5604812, room: 13938000 },
];

/// A walk goes over all Peeks of one set, rank and range of colours. Every step changes the face and the hair.
pub(crate) static WALKS: [Walk; 5] = [
    Walk { set: 1, rank: 0, first_pair: 0, pairs: 115, pair_step: 96, faces: 14181, face_step: 8764 },
    Walk { set: 1, rank: 1, first_pair: 0, pairs: 115, pair_step: 96, faces: 25050, face_step: 15487 },
    Walk { set: 1, rank: 2, first_pair: 0, pairs: 115, pair_step: 96, faces: 70470, face_step: 43553 },
    Walk { set: 1, rank: 3, first_pair: 0, pairs: 115, pair_step: 96, faces: 100056, face_step: 61841 },
    Walk { set: 1, rank: 4, first_pair: 0, pairs: 115, pair_step: 96, faces: 121200, face_step: 74909 },
];

/// For each set, how many of every 10,000 ids that count up get each rank.
pub(crate) static QUOTAS: [[u32; 5]; 1] = [
    [5781, 2723, 1013, 427, 56],
];
