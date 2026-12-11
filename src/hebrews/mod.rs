use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Hebrews",
    number: 1,
    title: "The Son and the angels",
    verses: 14,
    run: ch01::run,
}];
