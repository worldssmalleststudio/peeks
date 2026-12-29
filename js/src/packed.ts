/** The small number that a character of a packed table stands for. */
export const valueAt = (packed: string, i = 0) => packed.charCodeAt(i) - 48;

/** The parts of a packed table in which all have the same length. */
export const cut = (packed: string, length: number): readonly string[] => packed.match(RegExp(`.{${length}}`, 'g'))!;

export type Look = readonly [eyes: number, gap: number, cheeks: number, mouth: number];
/** The looks in a line of LOOKS. */
export const looksOf = (packed: string) =>
  packed.split(' ').flatMap((group) => {
    const [eyes, gap, cheeks, ...mouths] = Array.from(group, Number) as [number, number, number, ...number[]];
    return mouths.map((mouth): Look => [eyes, gap, cheeks, mouth]);
  });

/** The cells of a picture that are not empty. */
export type Picture = readonly (readonly [x: number, y: number, colour: number])[];
export const pictureOf = (rows: string): Picture =>
  rows.split('/').flatMap((row, y) =>
    Array.from(row, (digit, x) => [x, y, parseInt(digit, 16)] as const).filter(([, , colour]) => colour),
  );
