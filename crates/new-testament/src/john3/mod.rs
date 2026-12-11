use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "3 John",
    number: 1,
    title: "The elder writes to Gaius",
    verses: 14,
    run: ch01::run,
}];
