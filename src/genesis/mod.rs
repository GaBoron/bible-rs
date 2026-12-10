use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Genesis",
    number: 1,
    title: "Creation",
    verses: 31,
    run: ch01::run,
}];
