# Peeks

A little pixel face for every person, made from their email or user id. There are 954,258,504 of them, the same in Blood,
[on the web, in Rust and in Python](https://github.com/worldssmalleststudio/peeks).

```sh
blood pkg add github:worldssmalleststudio/peeks@blood-v0.2.0 --path blood --name peeks
```

```blood
let peek = peeks.Peek.of("mia@example.com")
assert peek.number() == 201069322
let svg = peek.svg(size: .Some(48), title: "Mia")
```

Made with Blood 0.0.28. Blood changes a lot before its 1.0, so use that version: `blood toolchain use 0.0.28`. No
dependencies, no C code, and it asks for no access to files or the network.

- `Peek.of(text)` gives the Peek for an email, user id or other text.
- `number()` is what to save, a `u32`, and `Peek.from_number(n)` brings it back. It is `.None` for a number that does not
  exist.
- `svg(size:, title:)`, `pixels()` and `rgba(size)` draw it. Without options, write `svg(.{})`. An SVG is hidden from screen
  readers unless it has a title. Use sizes that are multiples of 12, like 24, 36 and 48, or some squares come out wider than
  others.
- `rank()`, `stars()`, `parts()` and `wears()` tell how special it is. `rank()` is a position in `RANKS`, and the parts are
  positions in `POSES`, `WEAR`, `HEADS` and `EYES`. Names in those lists may change, so compare positions.
- `on_face()` is `.Some("big tear")` for one with tears, a sticker or a muffler, also when it wears a hat.
- `frame(offset)` and `frame_rgba(offset, size)` draw it on the way in from its `edge()`. `peeks.motion.slide` and
  `peeks.motion.hop` give the offsets, with the timing of the web package.

`blood run peeks.examples.main -- mia@example.com` in this folder prints a face, see [examples/face.blood](examples/face.blood).

## Letting people choose colours

`pair_colours(i)` gives the 392 colour pairs, for `i` below `PAIR_COUNT`. `pairs()` lists the ones that a face comes in, and
`with_pair` gives the same face, and the same rank, in another one.

```blood
let peek = peeks.Peek.of("mia@example.com")
for pair in peek.pairs() {
    if peek.with_pair(pair) is .Some(other) { show(other.svg(size: .Some(48))) }
}
```

## Keep everybody's face

New designs come in sets, and a number always gives the same picture. So save the number at sign-up and draw from that. If
you save nothing, pass the set:

```blood
let upgrades: Vec<u64> = [] // later, when your app went over to set 2, then to set 3, and so on
let peek = peeks.Peek.of_set("mia@example.com", peeks.set_for(20261231u64, upgrades))
```

`of_set` is `.None` for a set that this version does not have. Without a set it is set 1, until a new major
version, or a new 0.x before 1.0. [More about this](https://github.com/worldssmalleststudio/peeks#keep-everybodys-face).

## Nobody shares a face

Two people can get the same Peek, so your app has to look in its own database. `next_free` goes through the others of the
same rank, each with another face and other hair.

```blood
let mia = peeks.Peek.of("mia@example.com")
let free = mia.next_free { peek => peek == mia }
```

It suggests, but it does not reserve. Save the number in a column with a unique constraint, and ask again if the insert
fails. If your check can fail, loop over `candidates()`. If your users are numbered 0, 1, 2 and so on, `Peek.from_id(id)`
needs no database. [More about both](https://github.com/worldssmalleststudio/peeks#two-people-can-get-the-same-peek).

## Licence

MIT or Apache-2.0, whichever you prefer.
