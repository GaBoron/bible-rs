use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "2 John",
    number: 1,
    title: "The elder writes to the elect lady",
    verses: 13,
    run: ch01::run,
}];
