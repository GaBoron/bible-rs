use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Titus",
    number: 1,
    title: "Titus and the task in Crete",
    verses: 16,
    run: ch01::run,
}];
