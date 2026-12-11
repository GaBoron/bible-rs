use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "2 Timothy",
    number: 1,
    title: "The gift and the charge",
    verses: 18,
    run: ch01::run,
}];
