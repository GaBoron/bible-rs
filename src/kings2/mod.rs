use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "2 Kings",
    number: 1,
    title: "Ahaziah dies and Joram succeeds in Israel",
    verses: 18,
    run: ch01::run,
}];
