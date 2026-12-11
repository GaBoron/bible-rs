use crate::Chapter;

mod ch01;
mod ch02;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "1 Thessalonians",
        number: 1,
        title: "Thanksgiving for the assembly",
        verses: 10,
        run: ch01::run,
    },
    Chapter {
        book: "1 Thessalonians",
        number: 2,
        title: "For you yourselves know, brothers, our visit to you wasn’t in…",
        verses: 20,
        run: ch02::run,
    },
];
