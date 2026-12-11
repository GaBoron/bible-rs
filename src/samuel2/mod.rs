use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "2 Samuel",
    number: 1,
    title: "David hears the news and laments Saul and Jonathan",
    verses: 27,
    run: ch01::run,
}];
