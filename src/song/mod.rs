use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Song of Solomon",
    number: 1,
    title: "The Song of songs and the beloved's first speech",
    verses: 17,
    run: ch01::run,
}];
