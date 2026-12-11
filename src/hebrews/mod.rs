use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;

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
    Chapter {
        book: "Hebrews",
        number: 3,
        title: "Moses and the faithful house",
        verses: 19,
        run: ch03::run,
    },
];
