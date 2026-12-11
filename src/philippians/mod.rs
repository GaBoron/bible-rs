use crate::Chapter;

mod ch01;
mod ch02;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Philippians",
        number: 1,
        title: "Thanksgiving from prison",
        verses: 30,
        run: ch01::run,
    },
    Chapter {
        book: "Philippians",
        number: 2,
        title: "Humility and service",
        verses: 30,
        run: ch02::run,
    },
];
