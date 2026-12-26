//! From a number to an SVG.
use crate::draw::GRID;
use crate::Peek;
use alloc::string::String;
use core::fmt::Write;

/// Options for [`Peek::svg`].
#[derive(Clone, Copy, Debug, Default)]
pub struct Svg<'a> {
    /// Width and height in pixels. `None` lets the page decide.
    pub size: Option<u32>,
    /// Read out by screen readers. Without one the picture is hidden from them, which is right
    /// when the name is already next to it.
    pub title: Option<&'a str>,
}

impl Peek {
    /// The picture as an SVG document.
    pub fn svg(self, options: Svg<'_>) -> String {
        let (colours, cells) = self.draw();
        let mut out = String::with_capacity(768);
        out.push_str(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12""#);
        if let Some(size) = options.size {
            push(&mut out, format_args!(r#" width="{size}" height="{size}""#));
        }
        out.push_str(r#" shape-rendering="crispEdges""#);
        match options.title {
            Some(title) if !title.is_empty() => {
                out.push_str(r#" role="img"><title>"#);
                title.chars().for_each(|c| push_escaped(&mut out, c));
                out.push_str("</title>");
            }
            _ => out.push_str(r#" aria-hidden="true">"#),
        }

        // The shapes never overlap: a colour lying under another would show as a thin rim when an
        // app rounds the corners.
        for (c, fill) in (0u8..).zip(colours) {
            if cells.contains(&c) {
                push(&mut out, format_args!(r##"<path fill="#{fill:06x}" d=""##));
                push_rectangles(&mut out, cells.map(|cell| cell == c));
                out.push_str(r#""/>"#);
            }
        }
        out.push_str("</svg>");
        out
    }
}

fn push(out: &mut String, text: core::fmt::Arguments<'_>) {
    out.write_fmt(text)
        .expect("writing to a String cannot fail");
}

/// Covers the marked cells with rectangles: from each uncovered cell go right, then down.
fn push_rectangles(out: &mut String, mut left: [bool; 144]) {
    for y in 0..GRID {
        for x in 0..GRID {
            let i = y * GRID + x;
            let w = left[i..(y + 1) * GRID].iter().take_while(|&&c| c).count();
            if w == 0 {
                continue;
            }
            let mut h = 0;
            while y + h < GRID {
                let row = &mut left[i + h * GRID..][..w];
                if row.contains(&false) {
                    break;
                }
                row.fill(false);
                h += 1;
            }
            for (letter, number) in [("M", x), (" ", y), ("h", w), ("v", h), ("h-", w)] {
                out.push_str(letter);
                if number > 9 {
                    out.push('1'); // it goes up to 12
                }
                out.push(char::from(b'0' + (number % 10) as u8));
            }
            out.push('z');
        }
    }
}

/// Escapes for XML, and swaps characters XML cannot hold for U+FFFD.
fn push_escaped(out: &mut String, c: char) {
    match c {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        '"' => out.push_str("&quot;"),
        '\t' | '\n' | '\r' => out.push(c),
        '\0'..='\x1f' | '\u{fffe}' | '\u{ffff}' => out.push('\u{fffd}'),
        _ => out.push(c),
    }
}
