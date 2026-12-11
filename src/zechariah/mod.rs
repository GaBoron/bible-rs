use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Zechariah",
    number: 1,
    title: "The summons to return and the horsemen",
    verses: 21,
    run: ch01::run,
}];
