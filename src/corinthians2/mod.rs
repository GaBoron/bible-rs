use crate::Chapter;

mod ch01;
mod ch02;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "2 Corinthians",
        number: 1,
        title: "Comfort in affliction",
        verses: 24,
        run: ch01::run,
    },
    Chapter {
        book: "2 Corinthians",
        number: 2,
        title: "But I determined this for myself, that I would not come…",
        verses: 17,
        run: ch02::run,
    },
];
