/** The small number that a character of a packed table stands for. */
export const valueAt = (packed: string, i = 0) => packed.charCodeAt(i) - 48;

/** The parts of a packed table in which all have the same length. */
export const cut = (packed: string, length: number): readonly string[] => packed.match(RegExp(`.{${length}}`, 'g'))!;
