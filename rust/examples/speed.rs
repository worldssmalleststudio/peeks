//! Times 1,000 avatars: `cargo run --release --example speed` (add `--features png` for PNG)
use peeks::{Peek, Svg};
use std::{hint::black_box, time::Instant};

fn time(label: &str, draw: impl Fn(&str) -> usize) {
    let names: Vec<String> = (0..1000)
        .map(|i| format!("person{i}@example.com"))
        .collect();
    let mut runs: Vec<f64> = (0..101)
        .map(|_| {
            let start = Instant::now();
            for name in &names {
                black_box(draw(black_box(name)));
            }
            start.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    runs.sort_by(f64::total_cmp);
    println!("{label:<16} {:>8.3} ms for 1,000 (median of 101)", runs[50]);
}

fn main() {
    time("number", |n| Peek::of(n).number() as usize);
    time("SVG", |n| Peek::of(n).svg(Svg::default()).len());
    time("RGBA 12px", |n| Peek::of(n).pixels().len());
    time("RGBA 96px", |n| Peek::of(n).rgba(96).len());
    #[cfg(feature = "png")]
    time("PNG 96px", |n| Peek::of(n).png(96).len());
}
