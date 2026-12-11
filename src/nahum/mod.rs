use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Nahum",
    number: 1,
    title: "The oracle concerning Nineveh",
    verses: 15,
    run: ch01::run,
}];
