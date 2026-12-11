use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Habakkuk",
        number: 1,
        title: "The prophet's complaint and the answer",
        verses: 17,
        run: ch01::run,
    },
    Chapter {
        book: "Habakkuk",
        number: 2,
        title: "The watch and the written vision",
        verses: 20,
        run: ch02::run,
    },
];
