use crate::Chapter;

mod ch01;
mod ch02;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "1 Peter",
        number: 1,
        title: "Hope in exile",
        verses: 25,
        run: ch01::run,
    },
    Chapter {
        book: "1 Peter",
        number: 2,
        title: "Living stones",
        verses: 25,
        run: ch02::run,
    },
];
