use crate::Chapter;

mod ch01;
mod ch02;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "2 Peter",
        number: 1,
        title: "Calling and remembered witnesses",
        verses: 21,
        run: ch01::run,
    },
    Chapter {
        book: "2 Peter",
        number: 2,
        title: "False teachers",
        verses: 22,
        run: ch02::run,
    },
];
