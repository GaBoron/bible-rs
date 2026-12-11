use crate::Chapter;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Matthew",
    number: 1,
    title: "The genealogy and the birth of Jesus",
    verses: 25,
    run: ch01::run,
}];
