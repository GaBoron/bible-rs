use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "1 John",
    number: 1,
    title: "The word of life and fellowship",
    verses: 10,
    run: ch01::run,
}];
