use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "2 Chronicles",
    number: 1,
    title: "Solomon at Gibeon and the request for wisdom",
    verses: 17,
    run: ch01::run,
}];
