use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Malachi",
    number: 1,
    title: "The opening oracle",
    verses: 14,
    run: ch01::run,
}];
