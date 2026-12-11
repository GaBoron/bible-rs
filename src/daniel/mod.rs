use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Daniel",
    number: 1,
    title: "The four youths in Babylon",
    verses: 21,
    run: ch01::run,
}];
