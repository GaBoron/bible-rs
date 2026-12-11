use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Philippians",
    number: 1,
    title: "Thanksgiving from prison",
    verses: 30,
    run: ch01::run,
}];
