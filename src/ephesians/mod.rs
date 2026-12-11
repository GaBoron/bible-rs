use crate::Chapter;

mod ch01;
mod ch02;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Ephesians",
        number: 1,
        title: "Blessing and thanksgiving",
        verses: 23,
        run: ch01::run,
    },
    Chapter {
        book: "Ephesians",
        number: 2,
        title: "One household",
        verses: 22,
        run: ch02::run,
    },
];
