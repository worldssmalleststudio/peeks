# Peeks

A little pixel face for every person, made from their email or user id. There are 954,258,504 of them, the same on the web,
[in Rust and in Python](https://github.com/worldssmalleststudio/peeks).

```sh
npm install @worldssmalleststudio/peeks
```

```js
import { peekNumber, peekSvg } from '@worldssmalleststudio/peeks';

const number = peekNumber('mia@example.com'); // 201069322
const svg = peekSvg(number, { size: 48, title: 'Mia' });
```

Or install nothing, and load it from a CDN:

```html
<div id="face"></div>
<script type="module">
  import { peekNumber, peekSvg } from 'https://cdn.jsdelivr.net/npm/@worldssmalleststudio/peeks@0.2.0/+esm';
  document.getElementById('face').innerHTML = peekSvg(peekNumber('mia@example.com'), { size: 96 });
</script>
```

The script tag needs `type="module"`. Keep the version in the link, so an update cannot change your page. jsDelivr, unpkg and
esm.sh all work.

No dependencies, and no DOM needed, so it runs in browsers, on servers and at the edge. ES modules with types. With gzip a
number and its SVG take 8.9 KB, and what you do not import is left out.

| | |
| --- | --- |
| `peekNumber(text, set)` | The number for an email, user id or other text. |
| `peekNumberFromId(id, set)` | The number for an id that counts up: 0, 1, 2 and so on. |
| `isPeekNumber(value)` | If it is a whole number that exists. Everything else here throws a `RangeError` for one that does not. |
| `peekSvg(number, { size, title })` | SVG text. Hidden from screen readers unless it has a title. |
| `peekDataUrl(number, { size, title })` | The same as a `data:` URL, for `<img>` or CSS. |
| `peekPixels(number, size)` | RGBA bytes, ready for `new ImageData(pixels, size)`. 12 by 12 unless you give a size. |
| `PAIRS` | All the 392 colour pairs: `{ hair, face, dark }`. |
| `pairOf(number)`, `pairsOf(number)` | Which pair a Peek has, and all those its face comes in. |
| `withPair(number, pair)` | The same face in another pair. |
| `RANKS`, `rankOf(number)`, `starsOf(number)` | The ranks: `{ name, chance, room }`. Which one a Peek has, and its stars. |
| `partsOf(number)` | Its `{ pose, wear, head, eyes }`. |
| `wears(number)` | What it wears, like `'crown'`, or how its hair is dyed or taped. If neither, the same as `onFace`. |
| `onFace(number)` | Its tears, sticker or muffler, like `'big tear'`, or `null`. See the list below. |
| `POSES`, `WEAR`, `HEADS`, `EYES` | All the choices for each part: `{ name, chance, stars }`. |
| `peekEdge(number)` | The edge it comes in from: `'bottom'`, `'top'`, `'left'` or `'right'`. |
| `nextFree(number, isTaken, set)` | The first number that is not taken. `isTaken` may be async. |
| `candidates(number, count, set)` | The first so many that `nextFree` tries, to ask your database about all at once. |
| `setFor(joined, upgrades)`, `NEWEST_SET` | The set for somebody who joined at that time, and the newest there is. |
| `PEEK_COUNT` | 954,258,504. They fit in a 32-bit integer. |

For a numeric user id that does not count up, use `peekNumber(String(id))`. Names of ranks and parts may change, so compare
positions.

What can be on a face: `'crying a river'`, `'laughing tears'`, `'trickle'`, `'big tear'`, `'sweat drop'`,
`'flower sticker'`, `'heart sticker'`, `'face paint'`, `'knitted muffler'`, `'muffler up to the nose'` and
`'muffler with a hanging end'`. Tape in the hair is `'two strips of tape'`, `'tape in three colours'`, `'taped lock'` or
`'little bits of tape'`, and `wears` says so. It also says `'ghost'`, `'shark hood'`, `'dino hood'`, `'bunny hood'`,
`'bear hood'`, `'cat hood'` or `'fox hood'`. Dyed hair is `'dyed stripe'`,
`'dyed patch'`, `'dyed half'`, `'dyed tips'`, `'slanted dye'`, `'grown-out roots'`, `'dyed roots'`, `'dyed middle'`,
`'checked hair'`, `'cow spots'`, `'dyed front locks'` or `'round spot'`. Hoods and the ghost come in the light colour pairs only,
and dyed hair only in the ones where the dye is strong, so let people choose from `pairsOf`.

## React

```jsx
import { Peek } from '@worldssmalleststudio/peeks/react';

<Peek name={user.email} />                    {/* decoration, next to a name */}
<Peek name={user.email} title={user.name} />  {/* on its own */}
<Peek number={user.peek} size={72} motion />  {/* slides in, hops, and ducks when it changes */}
```

It is 48 pixels wide unless you give a size. Use multiples of 12, like 24, 36 and 48, or some squares come out wider than
others.

It draws one `<svg>`, passes other props on to it, and has no state, so it works in server components. `motion` loads its
code the first time it is used, if your bundler splits code at `import()`.

A number that does not exist throws a `RangeError`, and in React that can take the whole page down. An older version of this
package also throws for the numbers of a newer set. So check a number that you did not make yourself:

```jsx
import { isPeekNumber } from '@worldssmalleststudio/peeks';

{isPeekNumber(user.peek) ? <Peek number={user.peek} /> : <Initials user={user} />}
```

In a list, `motion="hop"` leaves out the sliding in. Set `hop` while a mouse points at the row, and the Peek hops then. A tap
on a phone does not count here. Each row is a component of its own, because it has state:

```jsx
function Row({ user }) {
  const [pointed, setPointed] = useState(false);
  return (
    <button
      onPointerEnter={(event) => setPointed(event.pointerType === 'mouse')}
      onPointerLeave={() => setPointed(false)}
    >
      <Peek number={user.peek} size={24} motion="hop" hop={pointed} /> {user.name}
    </button>
  );
}
```

## Motion

```js
import { movePeek } from '@worldssmalleststudio/peeks/motion';

const motion = movePeek(document.querySelector('canvas'), number); // slides in, and hops when pointed at
motion.change(other); // ducks, and comes back as the other one
```

- `peekMotion(number, show)` does the same for your own drawing: it calls `show(number, offset)` for every new frame, and
  `peekFrame(number, offset, size)` gives the pixels.
- `peekMovingSvg(number, { size, title })` is an SVG that slides in once by itself, also inside an `<img>`. It has a `<style>`
  tag, which a strict content security policy blocks when the SVG is part of the page. Then it stands still. In an `<img>` it
  still moves.

Nothing runs while nothing moves. People who prefer reduced motion see the finished Peek at once.

## Letting people choose colours

```js
import { pairsOf, withPair } from '@worldssmalleststudio/peeks';

const choices = pairsOf(number).map((pair) => withPair(number, pair));
```

Draw the choices, and save the number that was picked. The face and the rank stay the same.

## Keep everybody's face

New designs come in sets, and a number always gives the same picture. So save the number at sign-up and draw from that. If
you save nothing, pass the set: `peekNumber(user.email, setFor(user.joined, UPGRADES))`, or `<Peek name={user.email} set={1} />`
in React. Without one it is set 1, until a new major version, or a new 0.x before 1.0.
[More about this](https://github.com/worldssmalleststudio/peeks#keep-everybodys-face).

## Nobody shares a face

Two people can get the same Peek, so your app has to look in its own database.
[Here is how](https://github.com/worldssmalleststudio/peeks#two-people-can-get-the-same-peek).

## Licence

MIT or Apache-2.0, whichever you prefer.
