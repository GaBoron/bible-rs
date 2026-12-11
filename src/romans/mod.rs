use crate::Chapter;

mod ch01;
mod ch02;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Romans",
        number: 1,
        title: "Paul's greeting to Rome",
        verses: 32,
        run: ch01::run,
    },
    Chapter {
        book: "Romans",
        number: 2,
        title: "Therefore you are without excuse, O man, whoever you are who…",
        verses: 29,
        run: ch02::run,
    },
];
