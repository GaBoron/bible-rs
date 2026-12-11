use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Obadiah",
    number: 1,
    title: "The oracle against Edom",
    verses: 21,
    run: ch01::run,
}];
