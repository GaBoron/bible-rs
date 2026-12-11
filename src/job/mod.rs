use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Job",
    number: 1,
    title: "Job of Uz and the four messages",
    verses: 22,
    run: ch01::run,
}];
