//! A dependency-free benchmark of in-process access, not process start-up time.

use bible_rs::{CHAPTERS, Replay};
use std::{
    hint::black_box,
    time::{Duration, Instant},
};

fn median(mut workload: impl FnMut()) -> Duration {
    let mut durations = [Duration::ZERO; 5];
    for elapsed in &mut durations {
        let start = Instant::now();
        workload();
        *elapsed = start.elapsed();
    }
    durations.sort_unstable();
    durations[2]
}

fn main() {
    let mut seed = 19u32;
    let mixed: [_; 256] = std::array::from_fn(|_| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        CHAPTERS[seed as usize % CHAPTERS.len()]
    });

    let independent = median(|| {
        for c in CHAPTERS {
            black_box(c.execute());
        }
    });
    let forward = median(|| {
        let mut cursor = Replay::default();
        while let Some((_, trace)) = cursor.advance() {
            black_box(trace);
        }
        black_box(cursor.world());
    });
    let independent_mixed = median(|| {
        for c in mixed {
            black_box(c.execute());
        }
    });
    let cursor_mixed = median(|| {
        let mut cursor = Replay::default();
        for c in mixed {
            black_box(cursor.seek(c.book, c.number));
        }
        black_box(cursor.world());
    });

    println!("All chapters independently: {independent:.3?}");
    println!("Single canonical sweep:     {forward:.3?}");
    println!("256 mixed, independent:    {independent_mixed:.3?}");
    println!("256 mixed, one cursor:      {cursor_mixed:.3?}");
}
