"""The same checks as js/test and rust/tests, on the same file: spec/vectors.json. Nothing needs to be installed.

The Rust tests check the odds of parts and ranks, and that nobody shares.

Run it from python/ with `python -m unittest discover tests`.
"""

import json
import os
import struct
import sys
import unittest
import zlib
from datetime import date
from itertools import islice
from pathlib import Path
from urllib.parse import unquote

sys.path.insert(0, str(Path(__file__).parents[1] / "src"))

from peeks import COUNT, NEWEST_SET, PAIRS, RANKS, Peek, motion, set_for

VECTORS = json.loads((Path(__file__).parents[2] / "spec/vectors.json").read_text("utf-8"))
TABLES = json.loads((Path(__file__).parents[2] / "spec/tables.json").read_text("utf-8"))
BLOCKS, DYED_PAIRS = TABLES["blocks"], TABLES["dyedPairs"]
# The full check looks at very many more Peeks. It takes minutes, see test.sh.
FULL = bool(os.environ.get("PEEKS_FULL"))
SETS = range(1, NEWEST_SET + 1)
# At most about 5,000 faces of a block, and of both sides.
FACES = [
    n
    for b in BLOCKS
    if b["set"] == 1
    for n in range(b["start"], b["start"] + b["faces"], -(-b["faces"] // 5000) | 1)
]


def place_of(peek):
    """The first number of its block, and which face of that block it is."""
    block = next(block for block in reversed(BLOCKS) if block["start"] <= peek.number)
    return block["start"], (peek.number - block["start"]) % block["faces"]


def fnv(values):
    h = 0xCBF29CE484222325
    for value in values:
        h = (h ^ value) * 0x100000001B3 & 0xFFFFFFFFFFFFFFFF
    return h


def fnv_of(digests):
    """One digest over other digests."""
    return f"{fnv(half for d in digests for half in (d >> 32, d & 0xFFFFFFFF)):016x}"


def colours(peek, offset=0):
    pixels = peek.frame(offset)
    return [int.from_bytes(pixels[i : i + 3]) for i in range(0, len(pixels), 4)]


def digests(numbers):
    return [fnv(colours(Peek(n))) for n in numbers]


def walk(case):
    """Goes through the Peeks there are to offer, up to the limit, and says what is wrong."""
    offers = dict(case["offers"])
    seen = bytearray(COUNT // 8 + 1)  # one bit each
    last = None
    numbers = islice(Peek(case["number"])._walk(case["set"]), case["limit"])  # the numbers of candidates(), but faster
    for i, last in enumerate(numbers):
        if seen[last >> 3] >> (last & 7) & 1:
            return f"{last} is offered twice"
        seen[last >> 3] |= 1 << (last & 7)
        if offers.pop(i, last) != last:
            return f"offer {i} is {last}"
    return None if (last, offers) == (case["last"], {}) else f"{last} is the last"


def read_png(file):
    """Width, height and RGBA bytes of a PNG with a palette and 4 bits for each pixel."""
    assert file[:8] == b"\x89PNG\r\n\x1a\n"
    chunks, at = {}, 8
    while at < len(file):
        length, name = struct.unpack(">I4s", file[at : at + 8])
        data = file[at + 8 : at + 8 + length]
        assert struct.unpack(">I", file[at + 8 + length : at + 12 + length])[0] == zlib.crc32(name + data)
        chunks[name] = data
        at += 12 + length
    width, height, *kind = struct.unpack(">IIBBBBB", chunks[b"IHDR"])
    assert kind == [4, 3, 0, 0, 0] and list(chunks) == [b"IHDR", b"PLTE", b"IDAT", b"IEND"]
    data, palette = zlib.decompress(chunks[b"IDAT"]), chunks[b"PLTE"]
    stride = (width + 1) // 2 + 1
    assert len(data) == stride * height
    out = bytearray()
    for y in range(height):
        assert data[y * stride] == 0
        for x in range(width):
            byte = data[y * stride + 1 + x // 2]
            code = byte & 15 if x % 2 else byte >> 4
            out += palette[code * 3 : code * 3 + 3] + b"\xff"
    return width, height, bytes(out)


class Vectors(unittest.TestCase):
    def test_count(self):
        self.assertEqual(VECTORS["count"], COUNT)

    def test_inputs(self):
        for case in VECTORS["inputs"]:
            with self.subTest(case["note"]):
                text = case["input"] * case.get("repeat", 1)
                self.assertEqual([Peek.of(text, set).number for set in SETS], case["numbers"])

    def test_ids_that_count_up(self):
        for id, *numbers in VECTORS["ids"]:
            with self.subTest(id):
                self.assertEqual([Peek.from_id(id, set).number for set in SETS], numbers)

    def test_one_picture_of_every_block_with_its_parts_stars_and_rank(self):
        for case in VECTORS["pictures"]:
            with self.subTest(case["number"]):
                peek = Peek(case["number"])
                for key, part in peek.parts._asdict().items():
                    self.assertEqual(part.name, case[key])
                self.assertEqual(
                    (peek.wears, peek.stars, RANKS[peek.rank].name), (case["wears"], case["stars"], case["rank"])
                )
                self.assertEqual(peek.on_face, case.get("onFace"))
                self.assertEqual(colours(peek), [int(case["key"][c], 16) for c in "".join(case["rows"])])
                self.assertEqual(peek.svg(), case["svg"])

    def test_svg_size_and_title(self):
        for case in VECTORS["svg"]:
            self.assertEqual(Peek(case["number"]).svg(size=case.get("size"), title=case.get("title")), case["svg"])

    def test_scaled_pixels(self):
        for case in VECTORS["scaled"]:
            self.assertEqual(f"{fnv(Peek(case['number']).rgba(case['size'])):016x}", case["digest"])

    def test_edges_frames_and_timing(self):
        case = VECTORS["motion"]
        for name, value in case["timing"].items():
            self.assertEqual(getattr(motion, name), value)
        names = ("bottom", "top", "left", "right")
        self.assertEqual(f"{fnv(names.index(Peek(n).edge) for n in FACES):016x}", case["edges"])
        for frame in case["frames"]:
            peek = Peek(frame["number"])
            self.assertEqual(peek.edge, frame["edge"])
            expected = [int(frame["key"][c], 16) for c in "".join(frame["rows"])]
            self.assertEqual(colours(peek, frame["offset"]), expected)
        peeks = [Peek(case["number"]) for case, block in zip(VECTORS["pictures"], BLOCKS) if block["set"] == 1]
        self.assertEqual(fnv_of(fnv(colours(p, offset)) for p in peeks for offset in range(-14, 15)), case["digest"])

    def test_order_of_free_numbers(self):
        """The first case goes past the end of its rank."""
        for case in VECTORS["next"]:
            with self.subTest(case["number"]):
                self.assertIsNone(walk(case))


class Api(unittest.TestCase):
    def test_what_does_not_exist_is_refused(self):
        for number in (-1, COUNT, 1.5, "5", True):
            self.assertRaises(ValueError, Peek, number)
        for id in (-1, 0.5, "7"):
            self.assertRaises(ValueError, Peek.from_id, id)
        self.assertRaises(ValueError, Peek(0).with_pair, len(PAIRS))
        self.assertRaises(ValueError, Peek(0).with_pair, -1)
        for set in (0, NEWEST_SET + 1, 1.5, None):
            self.assertRaises(ValueError, Peek.of, "mia", set)
            self.assertRaises(ValueError, Peek.from_id, 7, set)
            self.assertRaises(ValueError, Peek(0).candidates, set)
        for draw in (Peek(0).rgba, Peek(0).png, lambda size: Peek(0).svg(size=size)):
            self.assertRaises(ValueError, draw, 0)
        self.assertRaises(ValueError, Peek(0).frame, 0.5)
        self.assertRaises(TypeError, Peek.of, 42)

    def test_every_number_is_a_peek_without_holes(self):
        end = 0
        for block in BLOCKS:
            self.assertEqual(block["start"], end)
            end += block["faces"] * block["pairs"]
            pairs = Peek(block["start"]).pair, Peek(end - 1).pair
            first, last = block["firstPair"], block["firstPair"] + block["pairs"] - 1
            # Dyed hair counts the places in a list of its own.
            self.assertEqual(pairs, tuple(DYED_PAIRS[i]["pair"] for i in (first, last)) if "dyed" in block else (first, last))
        self.assertEqual(end, COUNT)
        self.assertLess(end, 2**31, "it fits in a 32-bit column of a database")

    def test_set_for_gives_the_set_an_app_had_when_somebody_joined(self):
        upgrades = [date(2027, 3, 1), date(2028, 1, 1)]
        self.assertEqual(set_for(date(2026, 12, 31), []), 1)
        self.assertEqual(set_for(date(2027, 2, 28), upgrades), 1)
        self.assertEqual(set_for(date(2027, 3, 1), upgrades), 2)
        self.assertEqual(set_for(date(2029, 1, 1), upgrades), 3)

    def test_half_an_emoji_is_read_as_the_replacement_character(self):
        self.assertEqual(Peek.of("a\ud83d"), Peek.of("a\ufffd"))
        self.assertEqual(Peek.of("\ud83d\ude00"), Peek.of("\U0001f600"))

    def test_data_url_holds_the_svg_and_is_safe_in_css(self):
        url = Peek(5).data_url(size=48, title="it's (me) \ud83d")
        self.assertRegex(url, r"^data:image/svg\+xml,[\w.~!*%-]+$")
        self.assertEqual(unquote(url.partition(",")[2]), Peek(5).svg(size=48, title="it's (me) \ud83d"))

    def test_png_holds_the_same_pixels(self):
        for number, size in ((161_000, 12), (161_000, 7), (COUNT - 1, 96), (5, 1), (90_000, 25)):
            self.assertEqual(read_png(Peek(number).png(size)), (size, size, Peek(number).rgba(size)))

    def test_changing_colours_keeps_the_face_and_the_rank(self):
        peek = Peek.of("mia@example.com")
        other = peek.with_pair(90)
        self.assertEqual((other.pair, place_of(other)), (90, place_of(peek)))
        self.assertEqual(other.with_pair(peek.pair), peek)
        for number in range(0, COUNT, 10_007):
            peek = Peek(number)
            self.assertIn(peek.pair, peek.pairs)
            other = peek.with_pair(peek.pairs[-1])
            self.assertEqual((other.rank, other.with_pair(peek.pair)), (peek.rank, peek))

    def test_next_free_stays_in_the_rank_and_always_changes_face_and_hair(self):
        peek = Peek.of("mia@example.com")
        self.assertEqual(peek.next_free(lambda _: False), peek)
        for pair in peek.pairs:
            before = peek.with_pair(pair)
            for _, after in zip(range(100), before.candidates()):
                if after != before:
                    self.assertEqual(after.rank, peek.rank)
                    self.assertNotEqual(place_of(after), place_of(before))
                    self.assertNotEqual(PAIRS[after.pair].hair, PAIRS[before.pair].hair)
                    self.assertFalse(PAIRS[after.pair].dark)
                before = after


if __name__ == "__main__":
    unittest.main()
