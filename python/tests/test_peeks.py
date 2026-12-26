"""The same checks as js/test and rust/tests, on the same file: spec/vectors.json. Nothing needs to be installed.

Run it from python/ with `python -m unittest discover tests`.
"""

import json
import os
import struct
import sys
import unittest
import zlib
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
from urllib.parse import unquote

sys.path.insert(0, str(Path(__file__).parents[1] / "src"))

from peeks import COUNT, EYES, HEADS, PAIRS, POSES, RANKS, SCHEME, WEAR, Peek, motion

VECTORS = json.loads((Path(__file__).parents[2] / "spec/vectors.json").read_text("utf-8"))
FACES = COUNT // len(PAIRS)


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
    """Goes through every Peek there is to offer, and says what is wrong."""
    offers = dict(case["offers"])
    seen = bytearray(COUNT)
    tried = last = 0
    for tried, peek in enumerate(Peek(case["number"]).candidates(), 1):
        last = peek.number
        if seen[last]:
            return f"{last} is offered twice"
        seen[last] = 1
        if offers.pop(tried - 1, last) != last:
            return f"offer {tried - 1} is {last}"
    return None if (tried, last, offers) == (case["tried"], case["last"], {}) else f"{tried} offers, {last} is the last"


def sign_ups(numbers):
    return [Peek.of(f"user{i}@example.com") for i in numbers]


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
    def test_scheme_and_count(self):
        self.assertEqual((VECTORS["scheme"], VECTORS["count"]), (SCHEME, COUNT))

    def test_inputs(self):
        for case in VECTORS["inputs"]:
            with self.subTest(case["note"]):
                self.assertEqual(Peek.of(case["input"] * case.get("repeat", 1)).number, case["number"])

    def test_ids_that_count_up(self):
        for id, number in VECTORS["ids"]:
            with self.subTest(id):
                self.assertEqual(Peek.from_id(id).number, number)

    def test_one_picture_of_every_kind_with_its_parts_stars_and_rank(self):
        for case in VECTORS["pictures"]:
            with self.subTest(case["number"]):
                peek = Peek(case["number"])
                for key, part in peek.parts._asdict().items():
                    self.assertEqual(part.name, case[key])
                self.assertEqual(
                    (peek.wears, peek.stars, RANKS[peek.rank].name), (case["wears"], case["stars"], case["rank"])
                )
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
        self.assertEqual(f"{fnv(names.index(Peek(n).edge) for n in range(FACES)):016x}", case["edges"])
        for frame in case["frames"]:
            peek = Peek(frame["number"])
            self.assertEqual(peek.edge, frame["edge"])
            expected = [int(frame["key"][c], 16) for c in "".join(frame["rows"])]
            self.assertEqual(colours(peek, frame["offset"]), expected)
        peeks = [Peek(case["number"]) for case in VECTORS["pictures"]]
        self.assertEqual(fnv_of(fnv(colours(p, offset)) for p in peeks for offset in range(-14, 15)), case["digest"])

    def test_every_face_and_every_free_number(self):
        """The two long ones, split over the processor cores."""
        sample = [*range(FACES), *(p * FACES + f for p in range(len(PAIRS)) for f in range(p, FACES, 421))]
        parts = [sample[i : i + 5000] for i in range(0, len(sample), 5000)]
        with ProcessPoolExecutor(os.cpu_count()) as pool:
            walks = pool.map(walk, VECTORS["next"])
            each = [digest for part in pool.map(digests, parts) for digest in part]
            self.assertEqual(list(walks), [None] * len(VECTORS["next"]))
        self.assertEqual(fnv_of(each), VECTORS["sample"])
        self.assertEqual(len(set(each[:FACES])), FACES, "all faces look different")


class Api(unittest.TestCase):
    def test_what_does_not_exist_is_refused(self):
        for number in (-1, COUNT, 1.5, "5", True):
            self.assertRaises(ValueError, Peek, number)
        for id in (-1, 0.5, "7"):
            self.assertRaises(ValueError, Peek.from_id, id)
        self.assertRaises(ValueError, Peek(0).with_pair, len(PAIRS))
        self.assertRaises(ValueError, Peek(0).with_pair, -1)
        for draw in (Peek(0).rgba, Peek(0).png, lambda size: Peek(0).svg(size=size)):
            self.assertRaises(ValueError, draw, 0)
        self.assertRaises(ValueError, Peek(0).frame, 0.5)
        self.assertRaises(TypeError, Peek.of, 42)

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
        self.assertEqual((other.pair, other.number % FACES), (90, peek.number % FACES))
        self.assertEqual(other.with_pair(peek.pair), peek)
        for face in range(0, FACES, 97):
            self.assertEqual(Peek(face).with_pair(90).rank, Peek(face).rank)

    def test_next_free_stays_in_the_rank_and_always_changes_face_and_hair(self):
        peek = Peek.of("mia@example.com")
        self.assertEqual(peek.next_free(lambda _: False), peek)
        for pair in range(len(PAIRS)):
            before = peek.with_pair(pair)
            for _, after in zip(range(100), before.candidates()):
                if after != before:
                    self.assertEqual(after.rank, peek.rank)
                    self.assertNotEqual(after.number % FACES, before.number % FACES)
                    self.assertNotEqual(PAIRS[after.pair].hair, PAIRS[before.pair].hair)
                    self.assertFalse(PAIRS[after.pair].dark)
                before = after


class Spread(unittest.TestCase):
    def fits(self, counts, shares):
        """Fails if the counts are further from the shares than chance explains."""
        scale = sum(counts) / sum(shares)
        chi = sum((count - share * scale) ** 2 / (share * scale) for count, share in zip(counts, shares, strict=True))
        free = len(counts) - 1
        self.assertLess((chi - free) / (2 * free) ** 0.5, 4, counts[:10])

    def test_sign_ups_get_the_odds_and_nobody_shares(self):
        """200,000 of them."""
        with ProcessPoolExecutor(os.cpu_count()) as pool:
            chunks = pool.map(sign_ups, (range(i, i + 5000) for i in range(0, 200_000, 5000)))
            everyone = [peek for some in chunks for peek in some]
        ranks, pairs = [0] * len(RANKS), [0] * sum(not pair.dark for pair in PAIRS)
        parts = {id(part): 0 for part in (*POSES, *WEAR)}
        free_parts = {id(part): 0 for part in (*HEADS, *EYES)}
        taken = set()
        moved = 0
        for peek in everyone:
            rank = peek.rank
            ranks[rank] += 1
            pairs[peek.pair] += 1
            pose, wear, head, eyes = peek.parts
            parts[id(pose)] += 1
            parts[id(wear)] += 1
            if pose is POSES[0] and wear is WEAR[0]:  # elsewhere head and eyes sometimes give way
                free_parts[id(head)] += 1
                free_parts[id(eyes)] += 1
            mine = peek.next_free(taken.__contains__)
            self.assertEqual(mine.rank, rank)
            self.assertNotIn(mine, taken)
            taken.add(mine)
            moved += mine != peek
        self.assertEqual(len(taken), 200_000)
        self.assertGreater(moved, 1000, "the run must really have had clashes")
        self.fits(ranks, [rank.chance for rank in RANKS])
        self.fits(pairs, [1] * len(pairs))
        for counts, choices in ((parts, POSES), (parts, WEAR), (free_parts, HEADS), (free_parts, EYES)):
            self.fits([counts[id(part)] for part in choices], [part.chance for part in choices])

    def test_ids_that_count_up_never_share_and_get_the_exact_ranks(self):
        seen = set()
        for block in range(10):
            counts = [0] * len(RANKS)
            for id in range(block * 10_000, block * 10_000 + 10_000):
                peek = Peek.from_id(id)
                counts[peek.rank] += 1
                seen.add(peek.number)
            for count, rank in zip(counts, RANKS):
                self.assertLess(abs(count - rank.chance * 10), 1)
        self.assertEqual(len(seen), 100_000)


if __name__ == "__main__":
    unittest.main()
