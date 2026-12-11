use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;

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
    Chapter {
        book: "2 Peter",
        number: 3,
        title: "Patience and the day of the Lord",
        verses: 18,
        run: ch03::run,
    },
];
