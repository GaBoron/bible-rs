use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;
mod ch04;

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
    Chapter {
        book: "Philippians",
        number: 3,
        title: "Paul's former grounds for confidence",
        verses: 21,
        run: ch03::run,
    },
    Chapter {
        book: "Philippians",
        number: 4,
        title: "Rejoicing and thanks for the gift",
        verses: 23,
        run: ch04::run,
    },
];
