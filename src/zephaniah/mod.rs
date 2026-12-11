use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Zephaniah",
    number: 1,
    title: "The day of the LORD",
    verses: 18,
    run: ch01::run,
}];
