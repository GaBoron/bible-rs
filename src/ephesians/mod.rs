use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Ephesians",
    number: 1,
    title: "Blessing and thanksgiving",
    verses: 23,
    run: ch01::run,
}];
