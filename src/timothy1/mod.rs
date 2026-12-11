use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "1 Timothy",
    number: 1,
    title: "The charge to Timothy",
    verses: 20,
    run: ch01::run,
}];
