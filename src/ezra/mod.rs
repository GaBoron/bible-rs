use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Ezra",
    number: 1,
    title: "The decree of Cyrus and the returned vessels",
    verses: 11,
    run: ch01::run,
}];
