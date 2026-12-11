use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Nehemiah",
    number: 1,
    title: "Nehemiah hears the state of Jerusalem",
    verses: 11,
    run: ch01::run,
}];
