# Peeks

A little pixel face for every person, made from their email or user id. There are 413,143,319 of them, the same in Rust,
[on the web and in Python](https://github.com/worldssmalleststudio/peeks).

```rust
use peeks::{Peek, Svg};

let peek = Peek::of("mia@example.com");
assert_eq!(peek.number(), 2037004);
let svg = peek.svg(Svg { size: Some(48), title: Some("Mia") });
```

No dependencies and no `std`, only `alloc`. The optional `png` feature adds `Peek::png`, and needs `std`.

- `Peek::of(text)` gives the Peek for an email, user id or other text.
- `number()` is what to save, and `Peek::from_number(n)` brings it back.
- `svg(options)`, `pixels()` and `rgba(size)` draw it. An SVG is hidden from screen readers unless it has a title.
  Use sizes that are multiples of 12, like 24, 36 and 48, or some squares come out wider than others.
- `rank()`, `stars()`, `parts()` and `wears()` tell how special it is. Names of ranks and parts may change, so compare
  positions.
- `frame(offset)` draws it on the way in from its `edge()`. The `motion` module has the timing of the web package.

## Letting people choose colours

`pairs()` lists the 127 colour pairs, `Peek::pairs` the ones that a face comes in, and `with_pair` gives the same face, and
the same rank, in another one.

```rust
use peeks::Peek;

let peek = Peek::of("mia@example.com");
let choices: Vec<Peek> = peek.pairs().filter_map(|pair| peek.with_pair(pair)).collect();
assert_eq!(choices.len(), 127);
```

## Keep everybody's face

New designs come in sets, and a number always gives the same picture. So save the number at sign-up and draw from that. An
`i32` is large enough. If you save nothing, pass the set:

```rust
use peeks::{set_for, Peek};

let upgrades = ["2026-12-01"]; // when your app started with set 2, and later when it went over to set 3
let peek = Peek::of_set("mia@example.com", set_for(&"2026-12-31", &upgrades)).unwrap();
assert_eq!(peek, Peek::of("mia@example.com"));
```

Without one it is set 2, until a new major version, or a new 0.x before 1.0.
[More about this](https://github.com/worldssmalleststudio/peeks#keep-everybodys-face).

## Nobody shares a face

Two people can get the same Peek, so your app has to look in its own database. `next_free` goes through the others of the
same rank, each with another face and other hair.

```rust
use peeks::Peek;

let taken = [Peek::of("mia@example.com")];
let free = Peek::of("mia@example.com").next_free(|peek| taken.contains(&peek)).unwrap();
assert_ne!(free, taken[0]);
```

It suggests, but it does not reserve. Save the number in a column with a unique constraint, and ask again if the insert
fails. For async checks, loop over `candidates()`. If your users are numbered 0, 1, 2 and so on, `Peek::from_id(id)` needs no
database. [More about both](https://github.com/worldssmalleststudio/peeks#two-people-can-get-the-same-peek).

## Licence

MIT or Apache-2.0, whichever you prefer.
