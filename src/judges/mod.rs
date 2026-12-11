use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Judges",
    number: 1,
    title: "Judah advances and old grants are remembered",
    verses: 36,
    run: ch01::run,
}];
