use crate::Chapter;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Philemon",
    number: 1,
    title: "Paul asks Philemon to receive Onesimus",
    verses: 25,
    run: ch01::run,
}];
