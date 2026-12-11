use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Lamentations",
    number: 1,
    title: "The lonely city",
    verses: 22,
    run: ch01::run,
}];
