use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "1 Samuel",
    number: 1,
    title: "Hannah's vow and the birth of Samuel",
    verses: 28,
    run: ch01::run,
}];
