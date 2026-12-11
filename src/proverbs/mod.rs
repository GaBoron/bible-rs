use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Proverbs",
    number: 1,
    title: "The purpose of the proverbs",
    verses: 33,
    run: ch01::run,
}];
