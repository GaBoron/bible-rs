use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "1 Peter",
    number: 1,
    title: "Hope in exile",
    verses: 25,
    run: ch01::run,
}];
