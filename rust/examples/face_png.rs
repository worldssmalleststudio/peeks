//! Saves a PNG: `cargo run --features png --example face_png -- mia@example.com mia.png`
use peeks::Peek;

fn main() -> std::io::Result<()> {
    let mut args = std::env::args().skip(1);
    let name = args.next().unwrap_or_default();
    let path = args.next().unwrap_or_else(|| "peek.png".into());
    std::fs::write(path, Peek::of(&name).png(480))
}
