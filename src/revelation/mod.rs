use crate::Chapter;

mod ch01;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Revelation",
    number: 1,
    title: "Patmos and the seven assemblies",
    verses: 20,
    run: ch01::run,
}];
