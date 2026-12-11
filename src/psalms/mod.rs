use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Psalms",
    number: 1,
    title: "Blessed is the man who doesn’t walk in the counsel…",
    verses: 6,
    run: ch01::run,
}];
