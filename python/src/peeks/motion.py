"""How the web package moves a Peek, for apps that want the same.

The offset is the one `Peek.frame` takes. It only changes in whole pixels: round it, and draw again when it changes.
"""

HIDDEN = 12
"""At this offset only hair is left."""

SLIDE_MS = 170
"""Sliding in takes this many milliseconds, and `SLIDE_MS_PER_PIXEL` more for every pixel.

With `u` going from -1 to 0 in that time and `s` for `SLIDE_OVERSHOOT`, the offset is where it started times
`-((s + 1) * u**3 + s * u**2)`.
"""
SLIDE_MS_PER_PIXEL = 24
"""See `SLIDE_MS`."""
SLIDE_OVERSHOOT = 2.1
"""How far it shoots past its place on the way in."""

DUCK_MS = 150
"""Going back behind the edge. With `t` going from 0 to 1, the offset is `12 * t**2`."""

HOP_MS = 260
"""A hop has offset -1 for the first half of this, and 0 for the other."""
