use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "1 Kings",
    number: 1,
    title: "Solomon is anointed at Gihon",
    verses: 53,
    run: ch01::run,
}];
