use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
mod ch03;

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
    Chapter {
        book: "Habakkuk",
        number: 3,
        title: "The prophet's prayer",
        verses: 19,
        run: ch03::run,
    },
];
