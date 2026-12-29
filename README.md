# Peeks

A little pixel face for every person, made from their email or user id.

![A wall of Peeks](assets/wall.svg)

- **The same text always gives the same face**, on the web, in Rust and in Python, down to the pixel.
- **870,125,260 different Peeks:** 6,851,380 faces, each in 127 colour pairs. People can change the colours and keep their face.
- **No network, no image files, no dependencies.** Everything is drawn on the spot as SVG or pixels.
- **They can move.** That code is only loaded if you use it.

A Peek is 12 by 12 squares, so use sizes like 24, 36 and 48. In between, some squares come out wider than others, and
also where the screen is scaled to 125%. [How native apps avoid that](rust/README.md#in-a-native-app).

## Web

```sh
npm install @worldssmalleststudio/peeks
```

```js
import { peekNumber, peekSvg } from '@worldssmalleststudio/peeks';

const number = peekNumber('mia@example.com'); // 2037004
const svg = peekSvg(number, { size: 48, title: 'Mia' });
```

```jsx
import { Peek } from '@worldssmalleststudio/peeks/react';

<Peek name="mia@example.com" size={48} style={{ borderRadius: 8 }} motion />
```

Or install nothing, and load it from a CDN:

```html
<div id="face"></div>
<script type="module">
  import { peekNumber, peekSvg } from 'https://cdn.jsdelivr.net/npm/@worldssmalleststudio/peeks@0.1.0/+esm';
  document.getElementById('face').innerHTML = peekSvg(peekNumber('mia@example.com'), { size: 96 });
</script>
```

The script tag needs `type="module"`. Keep the version in the link, so an update cannot change your page. jsDelivr, unpkg and
esm.sh all work.

More in [js/README.md](js/README.md).

## Rust

```sh
cargo add peeks
```

```rust
use peeks::{Peek, Svg};

let peek = Peek::of("mia@example.com");
assert_eq!(peek.number(), 2037004);
let svg = peek.svg(Svg { size: Some(48), title: Some("Mia") });
```

More in [rust/README.md](rust/README.md).

## Python

```sh
pip install peeks
```

```python
from peeks import Peek

peek = Peek.of("mia@example.com")
assert peek.number == 2037004
svg = peek.svg(size=48, title="Mia")
```

More in [python/README.md](python/README.md).

## Two people can get the same Peek

The number comes from the text alone, and a hash cannot promise that two texts never meet. With about 2,400 people there is
an even chance that at least two of them match. If that is fine, just draw from the email every time.

If nobody may share, save the number with the user and draw from that. An ordinary 32-bit integer column is enough. When
someone signs up, ask for the next free one:

```js
import { nextFree, peekNumber } from '@worldssmalleststudio/peeks';

async function givePeek(user) {
  while (true) {
    const number = await nextFree(peekNumber(user.email), (n) => db.peekExists(n));
    if (number === null) return null; // every Peek is taken
    try {
      await db.setPeek(user.id, number); // the column is UNIQUE
      return number;
    } catch (error) {
      // If someone else took it a moment ago, go round again. If not, something else is wrong.
      if (!(await db.peekExists(number))) throw error;
    }
  }
}
```

- **Only your database can promise that a face is not shared.** Two people can sign up at the same moment and both be told
  that a number is free, so the column needs a unique constraint and the code needs the retry. Asking again if the number is
  taken works with any database, but not inside a transaction: PostgreSQL, for one, answers nothing more there after an error.
- `nextFree` asks about one number at a time. To ask your database only once, look up many together:

  ```js
  const numbers = candidates(peekNumber(user.email), 50); // the same ones in the same order
  const taken = new Set(await db.takenPeeks(numbers)); // SELECT peek FROM users WHERE peek IN (...)
  const number = numbers.find((n) => !taken.has(n)); // undefined if all 50 are taken
  ```

  For the next 50, ask for more and leave out the ones you had: `candidates(first, 100).slice(50)`, with the same first number.

  In Rust that is `peek.candidates().take(50)`, and in Python `islice(peek.candidates(), 50)`.
- If a Peek is taken, the next one has the same rank, but another face and other hair. So nobody gets a near copy.
- Commons run out at about 2.9 million people in one app. After that, new people get something rarer.
- Look in your database again when somebody changes their colours. Another person can have that face in those colours.
- **When an account is deleted**, copies of its number can live on, for example in the member list of a team. If a new person
  then gets that number, they clash with the copy. So either never give out a number again, by keeping the used ones in a
  table of their own, or clear every copy before you delete the account.
- **People who are invited before they sign up** can have a face already. Make it from the email you invite, check it against
  accounts and invites, and save it with the invite. When they sign up, move the number to the account, and they keep their
  face. An invite that ends is like a deleted account.

**If your users are numbered 0, 1, 2 and so on**, `peekNumberFromId(user.id)` does this without a database. The first
2,880,000 ids all get different Peeks. Use it for all your users or for none, and only while they cannot change their colours.
Anyone can work out the id from the picture.

## On your page

- **Give it a thin line around it.** A light face on a light page, or dark hair on a dark page, can lose its outline. In CSS,
  `outline: 1px solid rgb(128 128 128 / 0.4)` works on both. A `border` can take its room from the picture, and then the
  squares are uneven.
- **If anybody can see the face or its number without logging in, make the number from a random account id.** From an email,
  somebody who guesses the address can make the same Peek and see that they are right.

## Ranks

Every Peek has four parts, and each part has its own chance and its own stars.

| Part | | Chance | Stars |
| --- | --- | --- | --- |
| Pose | Front | 90.7 in 100 | 0 |
| | Turned | 4.5 in 100 | 1 |
| | Hanging | 4.5 in 100 | 1 |
| | Stepping in | 0.3 in 100 | 5 |
| Wearing | Nothing | 84.5 in 100 | 0 |
| | Something small, like a bow or a fried egg | 12 in 100 | 1 |
| | Something special, like a crown or ski goggles | 3.5 in 100 | 3 |
| Head | Plain hair | 84 in 100 | 0 |
| | Ears or a tuft | 12 in 100 | 1 |
| | Dyed hair | 4 in 100 | 2 |
| | Tape in the hair, from set 3 on | 0 in 100 | 1 |
| Eyes | Both open | 87.9 in 100 | 0 |
| | Wink or twitch | 10 in 100 | 1 |
| | UwU | 2 in 100 | 2 |
| | Boom | 0.1 in 100 | 5 |
| | Tears, from set 3 on | 0 in 100 | 3 |
| | Cheek sticker, from set 3 on | 0 in 100 | 3 |
| | Knitted muffler, from set 3 on | 0 in 100 | 1 |
| | Muffler up to the nose, from set 3 on | 0 in 100 | 1 |
| | Muffler with a hanging end, from set 3 on | 0 in 100 | 2 |

These are the chances in set 2, which you get when you do not say which set. In set 3, tears and stickers come up 1.1 times in
100 each, the three mufflers 1.1, 0.8 and 0.3 times, and tape 2.6 times. Both eyes open go down to 83.5, plain hair to 81.4,
something special to 3, and stepping in to 0.2.

Some parts do not go together, and then one gives way. Add up the stars and you have the rank. The room is how many can be
given out before a rank is full.

| Rank | Stars | Chance | Room |
| --- | --- | --- | --- |
| Common | 0 | 57 in 100 | 1,630,815 |
| Uncommon | 1 | 24 in 100 | 3,231,270 |
| Rare | 2 | 14 in 100 | 273,552,110 |
| Epic | 3 or 4 | 5.2 in 100 | 76,153,920 |
| Mythic | 5 or more | 0.51 in 100 | 19,538,040 |

In set 3 these chances are 52, 26, 14, 6.7 and 0.52 in 100.

Ranks are only fair if the text is an account id or an email address you have checked. If it is a display name, people will
retype it until they get a Mythic.

## Keep everybody's face

New designs will come. Each release of them is a **set**, and a new set never changes a number that already exists. How
people keep their face depends on what your app remembers, best first:

1. **Save the number at sign-up, and draw from it.** It gives the same picture forever, in every later version. You need this
   anyway if nobody may share a face.
2. **If you save nothing, pass the set.** People who joined before your app upgraded get the set of that time, and later
   people the newest. `setFor` works it out from the day somebody joined and the days your own app upgraded:

   ```js
   import { peekNumber, setFor } from '@worldssmalleststudio/peeks';

   const UPGRADES = ['2027-01-01']; // the day this app started with set 2, and later the day it went over to set 3
   const number = peekNumber(user.email, setFor(user.joined, UPGRADES));
   ```

   Those are the dates of your app, not of a Peeks release. Nobody but you knows them.
3. **If you pass only a name, you get set 2**, and that stays so until a new major version, or a new 0.x version as long as
   there is no 1.0. Other updates never change a face, but nobody gets the new designs either. A name alone cannot tell old and new people apart.

**Upgrade what draws the numbers before what gives them out.** An older version of Peeks does not know the numbers of a newer
set and refuses to draw them. So if several apps share the saved numbers, first upgrade the ones that show faces.

### The sets so far

| Set | | Different Peeks |
| --- | --- | --- |
| 1 | The first faces, hats and glasses | 42,756,455 |
| 2 | All of those, and shoes, socks, traffic cones, fried eggs, cats, sunglasses, ski goggles, an eye patch and dyed hair | 413,143,319 |
| 3 | All of those, and sixteen more haircuts, tape in the hair, mufflers, tears, a sweat drop, stickers on the cheek and face paint | 870,125,260 |

Set 2 is what you get when you do not say which. For only the designs of set 1 pass 1, and for the newest ones pass 3:

| | |
| --- | --- |
| Web | `peekNumber(email, 1)`, `peekNumberFromId(id, 1)`, `nextFree(number, isTaken, 1)` |
| React | `<Peek name={email} set={1} />` |
| Rust | `Peek::of_set(email, 1)`, `Peek::from_id_of_set(id, 1)`, `peek.candidates_of_set(1)` |
| Python | `Peek.of(email, 1)`, `Peek.from_id(id, 1)`, `peek.next_free(is_taken, 1)` |

About one text in six gets another face in set 2 than in set 1, and more than two in five get another in set 3 than in set 2. So choose one
before people have a face.

## Working on Peeks

You need Rust, Python 3.11 or later, and Node 22 or later.

```sh
cd js && npm ci && cd ..
./test.sh                 # all three test suites, in under a minute
./test.sh full            # looks at very many more Peeks and takes minutes, GitHub does it too
cd js && npm run demo     # builds demo/dist/index.html, open it in a browser
```

- [design/drawing.mjs](design/drawing.mjs) has the colours, shapes, things to wear and chances. After a change, run
  `node design/settle.mjs` to write the tables and test vectors again.
- Never change anything of a released set. New designs, and new colours for old ones, are blocks of a new set at the end.
  `node design/pretend.mjs` adds a pretend set to a copy and checks that everybody keeps their face.
- The web package has to stay small, and its tests have a limit for each size. So [js/src/colours.ts](js/src/colours.ts)
  works out most colours from short rules, and `settle.mjs` stops if no rule gives a new one. Then add a rule to both. In
  `js`, `npm run build` puts readable modules in `build` for the tests, and what is published, minified, in `dist`.
- [spec/SPEC.md](spec/SPEC.md) has the rules, for bringing Peeks to another language.

## Licence

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), whichever you prefer. Made by World's Smallest Studio.
