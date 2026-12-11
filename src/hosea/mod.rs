use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Hosea",
    number: 1,
    title: "Hosea and Gomer's children",
    verses: 11,
    run: ch01::run,
}];
