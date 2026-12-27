import { DYED_HAIR, NOTHING, blockOf } from './blocks.js';
import { rulesOf, type Rules } from './colours.js';
import { looksOf, pictureOf, type Look, type Picture } from './packed.js';
import { ACCESSORY_NAMES, DYED_NAMES, MARKS } from './tables.js';

/** A tear or a sticker. */
interface Mark {
  readonly name: string;
  /** Position in EYES. */
  readonly eyes: number;
  /** Where its picture goes, see SPEC.md. The row 0 is the first below the eyes. */
  readonly column: number;
  readonly follows: number;
  readonly row: number;
  /** The last row that the picture may start at. It is 0 for a drop on the hair. */
  readonly lowest: number;
  /** The choices of sides: 0 both, 1 left, 2 right. */
  readonly sides: readonly number[];
  readonly picture: Picture;
  readonly looks: readonly Look[];
  readonly rules: Rules;
  readonly variants: number;
}
const ALL_MARKS: readonly Mark[] = /* @__PURE__ */ MARKS.map((packed) => {
  const [name, places, picture, looks, colours] = packed.split('_') as [string, string, string, string, string];
  type Places = [eyes: number, column: number, follows: number, row: number, lowest: number, ...sides: number[]];
  const [eyes, column, follows, row, lowest, ...sides] = Array.from(places, (digit) => parseInt(digit, 16)) as Places;
  const rules = rulesOf(colours);
  const variants = rules[0]!.length;
  return {
    name, eyes, column, follows, row: row - 1, lowest, sides, picture: pictureOf(picture), looks: looksOf(looks), rules, variants,
  };
});
const countOf = ({ looks, variants, sides }: Mark) => looks.length * variants * sides.length;

/** How many choices there are for a position in EYES. What is on the hair needs a head with nothing on it. */
export const marksFor = (eyes: number, onHair: boolean): number =>
  ALL_MARKS.filter((mark) => mark.eyes === eyes && (onHair || mark.lowest)).reduce((sum, mark) => sum + countOf(mark), 0);

export interface Marked extends Mark {
  readonly look: Look;
  readonly variant: number;
  readonly side: number;
}
/** One of those choices. */
export function chooseMark(eyes: number, choice: number): Marked {
  for (const mark of ALL_MARKS) {
    if (mark.eyes !== eyes) continue;
    const { looks, variants, sides } = mark;
    if (choice < countOf(mark)) {
      const rest = Math.floor(choice / looks.length);
      return { ...mark, look: looks[choice % looks.length]!, variant: rest % variants, side: sides[Math.floor(rest / variants)]! };
    }
    choice -= countOf(mark);
  }
  throw new RangeError('No such tear or sticker');
}

/** The tears or the sticker on a face, for example `'big tear'`, or `null` for none. Colours do not matter. */
export function onFace(n: number): string | null {
  const { eyes, head, accessory, start, faces } = blockOf(n);
  const choices = marksFor(eyes, accessory <= NOTHING && head !== 1);
  // It is the highest digit of the face.
  return choices ? chooseMark(eyes, Math.floor(((n - start) % faces) / (faces / choices))).name : null;
}

/**
 * What a Peek wears, for example `'crown'`, or how its hair is dyed. If it is neither, what `onFace` says, or `null` for
 * nothing. Colours do not matter.
 */
export function wears(n: number): string | null {
  const { accessory } = blockOf(n);
  return ACCESSORY_NAMES[accessory] ?? DYED_NAMES[DYED_HAIR - accessory] ?? onFace(n);
}
