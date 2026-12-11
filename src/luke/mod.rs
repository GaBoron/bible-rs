use crate::Chapter;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Luke",
    number: 1,
    title: "The announcements and birth of John",
    verses: 80,
    run: ch01::run,
}];
