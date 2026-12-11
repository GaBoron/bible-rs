use crate::Chapter;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "John",
    number: 1,
    title: "The Word and John's testimony",
    verses: 51,
    run: ch01::run,
}];
