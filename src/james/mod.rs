use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "James",
    number: 1,
    title: "Trials and doing what is heard",
    verses: 27,
    run: ch01::run,
}];
