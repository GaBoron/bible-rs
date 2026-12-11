use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Deuteronomy",
    number: 1,
    title: "Moses opens the wilderness account in the fortieth year",
    verses: 46,
    run: ch01::run,
}];
