use crate::Chapter;

mod ch01;
mod ch02;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "James",
        number: 1,
        title: "Trials and doing what is heard",
        verses: 27,
        run: ch01::run,
    },
    Chapter {
        book: "James",
        number: 2,
        title: "Partiality and works",
        verses: 26,
        run: ch02::run,
    },
];
