use crate::Chapter;

mod ch01;
mod ch02;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Galatians",
        number: 1,
        title: "The greeting and Paul's account of his calling",
        verses: 24,
        run: ch01::run,
    },
    Chapter {
        book: "Galatians",
        number: 2,
        title: "Jerusalem and Antioch remembered",
        verses: 21,
        run: ch02::run,
    },
];
