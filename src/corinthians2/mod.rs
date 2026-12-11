use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "2 Corinthians",
    number: 1,
    title: "Comfort in affliction",
    verses: 24,
    run: ch01::run,
}];
