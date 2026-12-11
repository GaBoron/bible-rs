use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Ruth",
    number: 1,
    title: "Naomi returns to Bethlehem with Ruth",
    verses: 22,
    run: ch01::run,
}];
