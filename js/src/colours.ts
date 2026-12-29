import { cut } from './packed.js';
import { ACCENTS, COLOUR_RULES, DYED_PAIRS, DYES, FACES, HAIRS, WARM_FACES } from './tables.js';

// A colour is six hexadecimal digits. Most of them follow from the hair and the face by the rules below. That is a lot less
// to download than a list of them all. design/settle.mjs checks that the rules give what is in the design.

const WHITE = 'ffffff';
const BLACK = '1b1726';

const channels = (colour: string) => [0, 2, 4].map((i) => parseInt(colour.slice(i, i + 2), 16));

/** `t` percent of the way from one colour to another. */
const mix = (from: string, to: string, t: number) => {
  const end = channels(to);
  return channels(from)
    .map((v, i) => Math.floor((v * (100 - t) + end[i]! * t) / 100).toString(16).padStart(2, '0'))
    .join('');
};

export interface PairColours {
  /** Hair, face, ink, cheek and tongue. */
  colours: readonly [hair: string, face: string, ink: string, cheek: string, tongue: string];
  /** If it is a dark face. */
  dark: boolean;
  /** The character that stands for this hair in a rule: the first place it has in HAIRS, counting from the character 0. */
  hairIs: string;
  /** Once something needed them: the colours of small things, from the one that stands out most from this hair and face. */
  accents?: readonly string[];
}

export const PAIR_COLOURS: readonly PairColours[] = /* @__PURE__ */ HAIRS.match(/.{6}-?[A-`]+/g)!.flatMap((packed, _, all) => {
  const faces = cut(FACES, 6);
  const hair = packed.slice(0, 6);
  const dark = packed[6] === '-';
  const at = all.findIndex((other) => other.startsWith(hair) && (other[6] === '-') === dark);
  return Array.from(packed.slice(dark ? 7 : 6), (character): PairColours => {
    const index = character.charCodeAt(0) - 65;
    const face = faces[index]!;
    const light = mix(face, WHITE, 24);
    return {
      colours: dark
        ? [hair, face, hair, light, light]
        : [hair, face, mix(hair, '140e22', 78), index < WARM_FACES ? 'ff6b8e' : 'ff86a0', 'ff5f86'],
      dark,
      hairIs: String.fromCharCode(48 + at),
    };
  });
});

/** How far a colour is from both the hair and the face, over all three channels. */
const standsOut = (colour: string, { colours }: PairColours) =>
  Math.min(...colours.slice(0, 2).map((own) => channels(own).reduce((sum, v, i) => sum + Math.abs(v - channels(colour)[i]!), 0)));
/** The colours of small things, from the one that stands out most. */
const accentsOf = (pair: PairColours) =>
  cut(ACCENTS, 6)
    .map((accent) => ({ accent, score: standsOut(accent, pair) }))
    .sort((a, b) => b.score - a.score)
    .map(({ accent }) => accent);
/** The places for dyed hair: a colour pair, and the dyes it has there. */
export const DYED_PLACES: readonly { readonly pair: number; readonly dyes: readonly string[] }[] = /* @__PURE__ */ DYED_PAIRS.split(' ').flatMap(
  (packed) => {
    const [, letters, digits] = /^.([A-`]+)(.+)/.exec(packed)!;
    const dyes = Array.from(digits!, (digit) => cut(DYES, 6)[parseInt(digit, 16)]!);
    return Array.from(letters!, (letter) => {
      const face = cut(FACES, 6)[letter.charCodeAt(0) - 65];
      return { pair: PAIR_COLOURS.findIndex((own) => own.hairIs === packed[0] && own.colours[1] === face), dyes };
    });
  },
);

/** For each accessory, for each colour in its picture, a rule for every variant, or one if they are all the same. */
export type Rules = readonly (readonly string[])[];
export const rulesOf = (packed: string): Rules => packed.split(' ').map((variants) => variants.split('/'));
export const RULES: readonly Rules[] = /* @__PURE__ */ COLOUR_RULES.split(',').map(rulesOf);

/**
 * The colours of an accessory in a colour pair. A rule starts with a colour: six digits, or W for white, K for black, G for
 * gold, H, F and I for the hair, face and ink of the pair, or A for the accent of the variant. What can follow:
 *
 * - `K35`: 35 percent of the way to black, or to any other of those letters.
 * - `~`: on a dark face it is lighter. With a colour after it, it is that colour there.
 * - `!`, a colour of six digits, and characters: that colour for the hair that they stand for. There can be more of these.
 *
 * And there are three rules without a colour in front:
 *
 * - `+` and characters: the hair, but lighter where it is one that they stand for.
 * - `|` and six colours: the one at the position of the accent in ACCENTS.
 * - `=` and a colour for each set of colours of a hood. The first rule has those of the hood itself, and only sets whose hood
 *   stands out count.
 */
export function coloursOf(rules: Rules, variant: number, pair: PairColours): string[] {
  const { colours: [hair, face, ink], dark, hairIs } = pair;
  const A = (pair.accents ??= accentsOf(pair))[variant]!;
  const letters: Record<string, string> = { W: WHITE, K: BLACK, G: 'ffc83d', H: hair, F: face, I: ink, A };
  const colourOf = (code: string) => letters[code[0]!] ?? code.slice(0, 6);

  return rules.map((variants) => {
    const rule = variants[variant] ?? variants[0]!;
    if (rule[0] === '+') return rule.includes(hairIs) ? mix(hair, WHITE, 45) : hair;
    if (rule[0] === '=') {
      const hoods = cut(rules[0]![0]!.slice(1), 6);
      const fit = [...hoods.keys()].filter((i) => standsOut(hoods[i]!, pair) >= 130);
      return cut(rule.slice(1), 6)[fit[(hairIs.charCodeAt(0) - 48 + variant) % fit.length]!]!;
    }
    if (rule[0] === '|') return rule.slice(1).slice(ACCENTS.indexOf(A)).slice(0, 6);
    const colour = colourOf(rule);
    const [then, ...rest] = rule.slice(colour === rule.slice(0, 6) ? 6 : 1);
    const more = rest.join('');
    if (then === '~') return !dark ? colour : more ? colourOf(more) : mix(colour, WHITE, 72);
    if (then === '!') return more.split('!').find((other) => other.slice(6).includes(hairIs))?.slice(0, 6) ?? colour;
    return then ? mix(colour, colourOf(then), Number(more)) : colour;
  });
}
