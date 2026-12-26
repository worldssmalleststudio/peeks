import { GRID, checkSize, draw, type Drawing } from './draw.js';

export interface SvgOptions {
  /** Width and height in pixels. Leave out to let the page decide. */
  size?: number | undefined;
  /** Read out by screen readers. Leave out when the name is already next to the picture. */
  title?: string | undefined;
}

const ENTITIES: Record<string, string> = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' };

/** Escapes text for XML, and swaps characters XML cannot hold for U+FFFD. */
const escapeXml = (text: string) =>
  text
    .replace(/[^\t\n\r\u{20}-\u{d7ff}\u{e000}-\u{fffd}\u{10000}-\u{10ffff}]/gu, '\ufffd')
    .replace(/[&<>"]/g, (c) => ENTITIES[c]!);

/** The picture as an SVG document. Hidden from screen readers unless you give a title. */
export function peekSvg(n: number, { size, title }: SvgOptions = {}): string {
  const shapes = shapesOf(draw(n));
  let svg = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12"';
  if (size !== undefined) {
    checkSize(size);
    svg += ` width="${size}" height="${size}"`;
  }
  svg += ' shape-rendering="crispEdges"';
  svg += title ? ` role="img"><title>${escapeXml(title)}</title>` : ' aria-hidden="true">';
  for (const { fill, d } of shapes) svg += `<path fill="${fill}" d="${d}"/>`;
  return svg + '</svg>';
}

/** The SVG as a `data:` URL, safe in an `src` attribute and in CSS `url(...)`. */
export function peekDataUrl(n: number, options?: SvgOptions): string {
  const escaped = encodeURIComponent(peekSvg(n, options)).replace(/['()]/g, (c) => '%' + c.charCodeAt(0).toString(16));
  return 'data:image/svg+xml,' + escaped;
}

const COVERED = 255;

/**
 * One path for each colour, made of rectangles: from each cell that is left go right, then down. They never overlap. A
 * colour lying under another would show as a thin rim when an app rounds the corners.
 */
export function shapesOf({ colours, cells }: Drawing): { fill: string; d: string }[] {
  const left = cells.slice();
  const paths = colours.map(() => '');
  for (let i = 0; i < left.length; i++) {
    const colour = left[i]!;
    if (colour === COVERED) continue;
    const x = i % GRID;
    let w = 1;
    while (x + w < GRID && left[i + w] === colour) w++;
    let h = 1;
    down: for (let row = i + GRID; row < left.length; row += GRID, h++) {
      for (let at = row; at < row + w; at++) if (left[at] !== colour) break down;
      for (let at = row; at < row + w; at++) left[at] = COVERED;
    }
    paths[colour] += `M${x} ${(i - x) / GRID}h${w}v${h}h-${w}z`;
    i += w - 1;
  }
  return colours.map((colour, i) => ({ fill: '#' + colour, d: paths[i]! })).filter(({ d }) => d);
}
