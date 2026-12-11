use crate::Chapter;

mod ch01;
mod ch02;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "1 John",
        number: 1,
        title: "The word of life and fellowship",
        verses: 10,
        run: ch01::run,
    },
    Chapter {
        book: "1 John",
        number: 2,
        title: "Walking in light and love",
        verses: 29,
        run: ch02::run,
    },
];
