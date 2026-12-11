use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Jude",
    number: 1,
    title: "The appeal to contend and the final blessing",
    verses: 25,
    run: ch01::run,
}];
