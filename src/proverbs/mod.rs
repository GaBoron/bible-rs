use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
mod ch03;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Proverbs",
        number: 1,
        title: "The purpose of the proverbs",
        verses: 33,
        run: ch01::run,
    },
    Chapter {
        book: "Proverbs",
        number: 2,
        title: "My son, if you will receive my words, and…",
        verses: 22,
        run: ch02::run,
    },
    Chapter {
        book: "Proverbs",
        number: 3,
        title: "My son, don’t forget my teaching, but let your…",
        verses: 35,
        run: ch03::run,
    },
];
