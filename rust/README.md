# Peeks

A little pixel face for every person, made from their email or user id. There are 954,258,504 of them, the same in Rust,
[on the web and in Python](https://github.com/worldssmalleststudio/peeks).

```sh
cargo add peeks
```

```rust
use peeks::{Peek, Svg};

let peek = Peek::of("mia@example.com");
assert_eq!(peek.number(), 201069322);
let svg = peek.svg(Svg { size: Some(48), title: Some("Mia") });
```

No dependencies and no `std`, only `alloc`. The optional `png` feature adds `Peek::png`, and needs `std`.

- `Peek::of(text)` gives the Peek for an email, user id or other text.
- `number()` is what to save, a `u32`, and `Peek::from_number(n)` brings it back.
- `svg(options)`, `pixels()` and `rgba(size)` draw it. An SVG is hidden from screen readers unless it has a title.
  Use multiples of 12 pixels, like 24, 36 and 48, or some squares come out wider than others.
- `rank()`, `stars()`, `parts()` and `wears()` tell how special it is. Names of ranks and parts may change, so compare
  positions.
- `on_face()` is `Some("big tear")` for one with tears, a sticker or a muffler, also when it wears a hat. There are
  `crying a river`, `laughing tears`, `trickle`, `big tear`, `sweat drop`, `flower sticker`, `heart sticker`, `face paint`,
  `knitted muffler`, `muffler up to the nose` and `muffler with a hanging end`. Tape in the hair is `two strips of tape`,
  `tape in three colours`, `taped lock` or `little bits of tape`, and `wears` says so.
  It also says `ghost`, `shark hood`, `dino hood`, `bunny hood`, `bear hood`, `cat hood` or `fox hood`.
- `frame(offset)` and `frame_rgba(offset, size)` draw it on the way in. They know its edge, so do not move the picture as
  well, or it moves twice. `motion::slide` and `motion::hop` give the offsets, with the timing of the web package.

## In a native app

**Work out the size in pixels of the screen, not in points of the layout.** At a scale of 125%, 24 points are 30 pixels, and
30 is no multiple of 12. So take the nearest one that is, and let the face be a little larger or smaller:

```rust
let (points, scale) = (24.0_f32, 1.25);
let size = 12 * (points * scale / 12.0).round() as u32;
assert_eq!(size, 36);
```

With Iced 0.14 and its `image` feature:

```rs
use iced::widget::image::{self, FilterMethod, Handle};
use peeks::{motion, Peek, GRID};
use std::time::Instant;

struct Face {
    peek: Peek,
    size: u32, // in pixels of the screen
    points: f32,
    offset: i32,
    handle: Handle,
}

impl Face {
    fn new(peek: Peek, points: f32, scale: f32) -> Self {
        let square = (points * scale / GRID as f32).round().max(1.0) as u32;
        let size = GRID as u32 * square;
        // Already at its final size: Iced's software renderer can put a 12 by 12 picture a whole square off.
        let handle = Handle::from_rgba(size, size, peek.rgba(size));
        Self { peek, size, points: size as f32 / scale, offset: 0, handle }
    }

    /// Call this before the first view, and then for every frame until it says that it is over.
    fn slide_in(&mut self, started: Instant) -> bool {
        let ms = started.elapsed().as_millis() as u32;
        let offset = motion::slide(motion::HIDDEN, ms);
        if offset != self.offset {
            self.offset = offset;
            // Not png(): Iced can decode that in the background, and then it comes a frame late.
            let pixels = self.peek.frame_rgba(offset, self.size);
            self.handle = Handle::from_rgba(self.size, self.size, pixels);
        }
        ms >= motion::SLIDE_MS + GRID as u32 * motion::SLIDE_MS_PER_PIXEL
    }

    fn view(&self) -> image::Image {
        // Make no handle here: each new one is a new picture for the renderer.
        iced::widget::image(self.handle.clone())
            .width(self.points)
            .height(self.points)
            .filter_method(FilterMethod::Nearest) // the default one blurs the squares
    }
}
```

- **A spring** can give the offset too: round it, and `frame` also draws what goes past the resting place. Stop when what is
  left of the swing is less than half a square. The rounded offset stays at 0 from then on, but the spring would go on asking
  for frames.
- **A thin outline and slightly rounded corners** help on light and dark pages. One grey at 40%, `rgba(128, 128, 128, 0.4)`,
  works on both. Round the corners by about one square.
- **If people can see the face or its number without logging in**, make the number from a random id. With an email
  address, somebody could check a guess.

## Letting people choose colours

`pairs()` lists the 392 colour pairs, `Peek::pairs` the ones that a face comes in (a hood or a ghost has no dark ones, and dyed hair has only those where the dye is strong), and `with_pair` gives the same face, and
the same rank, in another one.

```rust
use peeks::Peek;

let peek = Peek::of("mia@example.com");
let choices: Vec<Peek> = peek.pairs().filter_map(|pair| peek.with_pair(pair)).collect();
assert_eq!(choices.len(), 392);
```

## Keep everybody's face

New designs come in sets, and a number always gives the same picture. So save the number at sign-up and draw from that. An
`i32` is large enough. If you save nothing, pass the set:

```rust
use peeks::{set_for, Peek};

let upgrades: [&str; 0] = []; // later, when your app went over to set 2, then to set 3, and so on
let peek = Peek::of_set("mia@example.com", set_for(&"2026-12-31", &upgrades)).unwrap();
assert_eq!(peek, Peek::of("mia@example.com"));
```

Without one it is set 1, until a new major version, or a new 0.x before 1.0. So if your app saves faces, make them with
`Peek::of_set(id, 1)` or save the number. Then an update cannot change a face that was not saved yet.

`from_number` gives `None` for a number from a newer set than this version knows. Keep the saved number, and show no face or
a neutral picture until the app is updated. Never show another face instead.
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
