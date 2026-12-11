use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Micah",
    number: 1,
    title: "The word concerning Samaria and Jerusalem",
    verses: 16,
    run: ch01::run,
}];
