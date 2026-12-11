use crate::Chapter;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Acts",
    number: 1,
    title: "The ascension and the choice of Matthias",
    verses: 26,
    run: ch01::run,
}];
