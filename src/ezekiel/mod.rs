use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Ezekiel",
    number: 1,
    title: "The vision by the Chebar",
    verses: 28,
    run: ch01::run,
}];
