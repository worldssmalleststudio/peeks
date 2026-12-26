import { NEWEST_SET } from './tables.js';

/** The set of designs for a call that does not ask for one. It stays the same until a new major version. */
export const DEFAULT_SET = 1;

export function checkSet(set: number): void {
  if (!Number.isInteger(set) || set < 1 || set > NEWEST_SET) {
    throw new RangeError(`A set is a whole number from 1 to ${NEWEST_SET}, got ${set}`);
  }
}

/**
 * The set for somebody who joined at a certain time, for apps that do not save the number. `upgrades` are the times when
 * your app itself went over to set 2, set 3 and so on, in that order. Leave it empty while there is only one set.
 */
export function setFor(joined: Date | number | string, upgrades: readonly (Date | number | string)[]): number {
  const [at, ...since] = [joined, ...upgrades].map((time) => {
    const ms = new Date(time).getTime();
    if (Number.isNaN(ms)) throw new RangeError(`This is not a time: ${time}`);
    return ms;
  });
  return 1 + since.filter((time) => time <= at!).length;
}
