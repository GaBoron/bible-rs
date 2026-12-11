use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Galatians",
    number: 1,
    title: "The greeting and Paul's account of his calling",
    verses: 24,
    run: ch01::run,
}];
