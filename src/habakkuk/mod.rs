use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Habakkuk",
    number: 1,
    title: "The prophet's complaint and the answer",
    verses: 17,
    run: ch01::run,
}];
