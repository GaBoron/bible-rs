use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "2 Peter",
    number: 1,
    title: "Calling and remembered witnesses",
    verses: 21,
    run: ch01::run,
}];
