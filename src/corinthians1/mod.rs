use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "1 Corinthians",
    number: 1,
    title: "The greeting and the divisions at Corinth",
    verses: 31,
    run: ch01::run,
}];
