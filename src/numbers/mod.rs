use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Numbers",
    number: 1,
    title: "Moses and Aaron enroll the tribes at Sinai",
    verses: 54,
    run: ch01::run,
}];
