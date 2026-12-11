use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Haggai",
    number: 1,
    title: "Haggai calls the remnant back to the work",
    verses: 15,
    run: ch01::run,
}];
