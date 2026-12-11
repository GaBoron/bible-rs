use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "2 Thessalonians",
    number: 1,
    title: "Thanksgiving amid hardships",
    verses: 12,
    run: ch01::run,
}];
