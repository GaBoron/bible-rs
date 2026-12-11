use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Amos",
    number: 1,
    title: "The words of Amos and the neighboring nations",
    verses: 15,
    run: ch01::run,
}];
