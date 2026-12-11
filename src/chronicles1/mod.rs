use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "1 Chronicles",
    number: 1,
    title: "From Adam to the peoples descended from Esau",
    verses: 54,
    run: ch01::run,
}];
