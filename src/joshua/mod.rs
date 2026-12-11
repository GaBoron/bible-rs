use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Joshua",
    number: 1,
    title: "Joshua receives the charge to cross",
    verses: 18,
    run: ch01::run,
}];
