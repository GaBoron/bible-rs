use crate::Chapter;

mod ch01;
mod ch02;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Hebrews",
        number: 1,
        title: "The Son and the angels",
        verses: 14,
        run: ch01::run,
    },
    Chapter {
        book: "Hebrews",
        number: 2,
        title: "Therefore we ought to pay greater attention to the things that…",
        verses: 18,
        run: ch02::run,
    },
];
