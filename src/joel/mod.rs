use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Joel",
    number: 1,
    title: "The locusts and the call to lament",
    verses: 20,
    run: ch01::run,
}];
