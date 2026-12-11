use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Jonah",
    number: 1,
    title: "Jonah flees and is swallowed",
    verses: 17,
    run: ch01::run,
}];
