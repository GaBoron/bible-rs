use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;
mod ch04;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Romans",
        number: 1,
        title: "Paul's greeting to Rome",
        verses: 32,
        run: ch01::run,
    },
    Chapter {
        book: "Romans",
        number: 2,
        title: "Therefore you are without excuse, O man, whoever you are who…",
        verses: 29,
        run: ch02::run,
    },
    Chapter {
        book: "Romans",
        number: 3,
        title: "Then what advantage does the Jew have? Or what is the…",
        verses: 31,
        run: ch03::run,
    },
    Chapter {
        book: "Romans",
        number: 4,
        title: "What then will we say that Abraham, our forefather, has found…",
        verses: 25,
        run: ch04::run,
    },
];
