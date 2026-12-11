use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Romans",
    number: 1,
    title: "Paul's greeting to Rome",
    verses: 32,
    run: ch01::run,
}];
