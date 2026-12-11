use crate::Chapter;

mod ch01;
mod ch02;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "1 Corinthians",
        number: 1,
        title: "The greeting and the divisions at Corinth",
        verses: 31,
        run: ch01::run,
    },
    Chapter {
        book: "1 Corinthians",
        number: 2,
        title: "When I came to you, brothers, I didn’t come with excellence…",
        verses: 16,
        run: ch02::run,
    },
];
