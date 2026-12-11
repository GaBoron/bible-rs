use crate::Chapter;

mod ch01;
mod ch02;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "John",
        number: 1,
        title: "The Word and John's testimony",
        verses: 51,
        run: ch01::run,
    },
    Chapter {
        book: "John",
        number: 2,
        title: "The sign at Cana",
        verses: 25,
        run: ch02::run,
    },
];
