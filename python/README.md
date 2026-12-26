# Peeks

A little pixel face for every person, made from their email or user id. There are 42,031,539 of them, the same in Python,
[on the web and in Rust](https://github.com/worldssmalleststudio/peeks).

```python
from peeks import Peek

peek = Peek.of("mia@example.com")
peek.number  # 1524460
svg = peek.svg(size=48, title="Mia")
```

No dependencies. Needs Python 3.11 or later.

- `Peek.of(text)` gives the Peek for an email, user id or other text.
- `number` is what to save, and `Peek(number)` brings it back. A number that does not exist raises a `ValueError`.
- `svg()`, `data_url()`, `png(size)` and `rgba(size)` draw it. An SVG is hidden from screen readers unless it has a title.
- `rank`, `stars`, `parts` and `wears` tell how special it is. Names of ranks and parts may change, so compare positions.
- `frame(offset, size)` draws it on the way in from its `edge`. `peeks.motion` has the timing of the web package.

## Letting people choose colours

`PAIRS` lists the 127 colour pairs, `pairs` the ones that a face comes in, and `with_pair` gives the same face, and the same
rank, in another one.

```python
from peeks import Peek

peek = Peek.of("mia@example.com")
choices = [peek.with_pair(pair) for pair in peek.pairs]
```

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
