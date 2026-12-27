"""What must stay as it is for each released set. The Rust and web tests have the same values.

If one of these fails, people would get another face than the one they have: change the code back, not the value. A new set
adds a line.
"""

import unittest
from concurrent.futures import ProcessPoolExecutor

from test_peeks import FULL, digests, fnv, fnv_of

from peeks import Peek
from peeks._blocks import BLOCKS
from peeks._tables import CHANCES

RELEASED = [
    {
        "layout": "e541761ec3c24d2a",
        "step": 1009,
        "pictures": "568829f52018ea3b",
        "all": "d246e100ea8359ab",
        "numbers": "8ac68c537b3d54b6",
    },
    {
        "layout": "ef63fc1c46603182",
        "step": 5003,
        "pictures": "bfd583dc60c8d40a",
        "all": "3d51e9dbdfdf8742",
        "numbers": "9b4a4aafbd70bba0",
    },
    {
        "layout": "dec22402d3215fe8",
        "step": 5003,
        "pictures": "2a65fd5018a6029d",
        "all": "7939824b1f05b161",
        "numbers": "e51b5da6fdbfbcbf",
    },
]


class Released(unittest.TestCase):
    def test_chances_and_blocks_never_change(self):
        for set, released in enumerate(RELEASED, 1):
            chances = [chance for part in CHANCES[set - 1] for chance in part]
            blocks = [n for b in BLOCKS if b.set == set for n in (*b.parts, *b[6:])]
            self.assertEqual(f"{fnv(chances + blocks):016x}", released["layout"])

    def test_pictures_never_change(self):
        """Up to 300 faces of every block, spread over all its faces and pairs, and others in each block."""
        for set, released in enumerate(RELEASED, 1):
            sample = [
                b.start + (i + at) % b.pairs * b.faces + (i + at * 300) * 3001 % b.faces
                for at, b in enumerate(BLOCKS)
                if b.set == set
                for i in range(min(b.faces, 300))
            ]
            self.assertEqual(fnv_of(digests(sample)), released["pictures"])

    @unittest.skipUnless(FULL, "only in the full check")
    def test_no_picture_ever_changes_with_many_more_of_them(self):
        """Every face once, but at most 50,000 of a block, and then every so many numbers, over all the pairs."""
        for set, released in enumerate(RELEASED, 1):
            mine = [block for block in BLOCKS if block.set == set]
            sample = [n for b in mine for n in range(b.start, b.start + b.faces, -(-b.faces // 50_000))]
            sample += range(mine[0].start, mine[-1].start + mine[-1].faces * mine[-1].pairs, released["step"])
            with ProcessPoolExecutor(3) as pool:
                parts = pool.map(digests, (sample[i : i + 5000] for i in range(0, len(sample), 5000)))
                self.assertEqual(fnv_of(digest for part in parts for digest in part), released["all"])

    def test_names_and_ids_get_the_same_peek_forever(self):
        for set, released in enumerate(RELEASED, 1):
            peeks = (p for i in range(10_000) for p in (Peek.of(f"user{i}@example.com", set), Peek.from_id(i, set)))
            self.assertEqual(f"{fnv(p.number for p in peeks):016x}", released["numbers"])

    def test_without_a_set_it_is_set_2_until_a_new_major_version(self):
        for id in range(1000):
            self.assertEqual(Peek.of(f"user{id}"), Peek.of(f"user{id}", 2))
            self.assertEqual(Peek.from_id(id), Peek.from_id(id, 2))


if __name__ == "__main__":
    unittest.main()
