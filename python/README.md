# Peeks

A little pixel face for every person, made from their email or user id. There are 954,258,504 of them, the same in Python,
[on the web and in Rust](https://github.com/worldssmalleststudio/peeks).

```sh
pip install peeks
```

```python
from peeks import Peek

peek = Peek.of("mia@example.com")
peek.number  # 201069322
svg = peek.svg(size=48, title="Mia")
```

No dependencies. Needs Python 3.11 or later.

- `Peek.of(text)` gives the Peek for an email, user id or other text.
- `number` is what to save, and `Peek(number)` brings it back. A number that does not exist raises a `ValueError`.
- `svg()`, `data_url()`, `png(size)` and `rgba(size)` draw it. An SVG is hidden from screen readers unless it has a title.
  Use sizes that are multiples of 12, like 24, 36 and 48, or some squares come out wider than others.
- `rank`, `stars`, `parts` and `wears` tell how special it is. Names of ranks and parts may change, so compare positions.
- `on_face` is `"big tear"` for one with tears, a sticker or a muffler, also when it wears a hat, and `None` for others. There
  are `crying a river`, `laughing tears`, `trickle`, `big tear`, `sweat drop`, `flower sticker`, `heart sticker`, `face paint`,
  `knitted muffler`, `muffler up to the nose` and `muffler with a hanging end`. Tape in the hair is `two strips of tape`,
  `tape in three colours`, `taped lock` or `little bits of tape`, and `wears` says so.
  It also says `ghost`, `shark hood`, `dino hood`, `bunny hood`, `bear hood`, `cat hood` or `fox hood`.
- `frame(offset, size)` draws it on the way in from its `edge`. `peeks.motion` has the timing of the web package.

## Letting people choose colours

`PAIRS` lists the 392 colour pairs, `pairs` the ones that a face comes in (a hood or a ghost has no dark ones, and dyed hair has only those where the dye is strong), and `with_pair` gives the same face, and the same
rank, in another one.

```python
from peeks import Peek

peek = Peek.of("mia@example.com")
choices = [peek.with_pair(pair) for pair in peek.pairs]
```

## Keep everybody's face

New designs come in sets, and a number always gives the same picture. So save the number at sign-up and draw from that. If
you save nothing, pass the set:

```python
from datetime import date
from peeks import Peek, set_for

UPGRADES = []  # later, when your app went over to set 2, then to set 3, and so on
peek = Peek.of("mia@example.com", set_for(date(2026, 12, 31), UPGRADES))
```

Without one it is set 1, until a new major version, or a new 0.x before 1.0.
[More about this](https://github.com/worldssmalleststudio/peeks#keep-everybodys-face).

## Nobody shares a face

Two people can get the same Peek, so your app has to look in its own database. `next_free` goes through the others of the
same rank, each with another face and other hair.

```python
from peeks import Peek

taken = {Peek.of("mia@example.com")}
free = Peek.of("mia@example.com").next_free(lambda peek: peek in taken)
assert free not in taken
```

It suggests, but it does not reserve. Save the number in a column with a unique constraint, and ask again if the insert
fails. For async checks, loop over `candidates()`. If your users are numbered 0, 1, 2 and so on, `Peek.from_id(id)` needs no
database. [More about both](https://github.com/worldssmalleststudio/peeks#two-people-can-get-the-same-peek).

## Licence

MIT or Apache-2.0, whichever you prefer.
