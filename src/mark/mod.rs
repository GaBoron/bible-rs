use crate::Chapter;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Mark",
    number: 1,
    title: "John, the baptism, and the first disciples",
    verses: 45,
    run: ch01::run,
}];
