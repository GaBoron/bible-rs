use crate::Chapter;
mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Exodus",
    number: 1,
    title: "Egypt oppresses the Israelites",
    verses: 22,
    run: ch01::run,
}];
