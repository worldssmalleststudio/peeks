//! Prints the number and SVG for a name: `cargo run --example face -- mia@example.com`
use peeks::{Peek, Svg};

fn main() {
    let name = std::env::args().nth(1).unwrap_or_default();
    let peek = Peek::of(&name);
    eprintln!("{name:?} is Peek {} of {}", peek.number(), peeks::COUNT);
    println!(
        "{}",
        peek.svg(Svg {
            size: Some(240),
            title: Some(&name)
        })
    );
}
