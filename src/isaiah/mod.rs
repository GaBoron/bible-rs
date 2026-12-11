use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Isaiah",
    number: 1,
    title: "The vision concerning Judah and Jerusalem",
    verses: 31,
    run: ch01::run,
}];
