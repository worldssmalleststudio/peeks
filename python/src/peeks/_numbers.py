"""The arithmetic behind the numbers."""

from __future__ import annotations

from collections.abc import Callable

_M32 = 0xFFFFFFFF
# The spaces that JavaScript trims. The ones that str.strip() takes are slightly different.
SPACES = "\t\n\v\f\r \xa0\u1680" + "".join(map(chr, range(0x2000, 0x200B))) + "\u2028\u2029\u202f\u205f\u3000\ufeff"


def whole(text: str) -> str:
    """Puts U+FFFD where there is only half of a surrogate pair."""
    return text.encode("utf-16-le", "surrogatepass").decode("utf-16-le", "replace")


def roller(text: str) -> Callable[[int], int]:
    """Rolls numbers from a text. Each call gives one from 0 up to `count`, not including it.

    All arithmetic is on 32 bits: a byte-wise hash into four words, then the sfc32 generator.
    """
    a, b, c, d = 0xDEADBEEF, 0x41C6CE57, 0x9E3779B9, 0x85EBCA6B
    for byte in text.encode():
        a = (a ^ byte) * 0x9E3779B1 & _M32
        b = (b ^ byte) * 0x5F356495 & _M32
        c = (c ^ byte) * 0x38B34AE5 & _M32
        d = (d ^ byte) * 0xA1E38B93 & _M32
        a ^= b >> 13
        b ^= c >> 11
        c ^= d >> 15
        d ^= a >> 12

    def roll(count: int) -> int:
        nonlocal a, b, c, d
        t = (a + b + d) & _M32
        a = b ^ b >> 9
        b = (c + (c << 3)) & _M32
        c = ((c << 21 | c >> 11) + t) & _M32
        d = (d + 1) & _M32
        return t % count

    for _ in range(16):
        roll(1)
    return roll


def mix(h: int) -> int:
    """Every bit of the input changes about half of the output. This is the end of MurmurHash3."""
    h &= _M32
    h = (h ^ h >> 16) * 0x85EBCA6B & _M32
    h = (h ^ h >> 13) * 0xC2B2AE35 & _M32
    return h ^ h >> 16


def shuffle(x: int, size: int, key: int) -> int:
    """Shuffles the numbers from 0 up to `size`, not including it, and says where `x` ends up.

    No two end up in the same place. This is a small cipher (a Feistel network), run again until the result is in range.
    """
    bits = (size - 1).bit_length()
    low = bits // 2
    low_mask, high_mask = (1 << low) - 1, (1 << bits - low) - 1
    while True:
        a, b = x >> low, x & low_mask
        for i in (1, 3):
            a ^= mix(mix(key + i) ^ b) & high_mask
            b ^= mix(mix(key + i + 1) ^ a) & low_mask
        x = a << low | b
        if x < size:
            return x
