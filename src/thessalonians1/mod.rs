use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "1 Thessalonians",
    number: 1,
    title: "Thanksgiving for the assembly",
    verses: 10,
    run: ch01::run,
}];
