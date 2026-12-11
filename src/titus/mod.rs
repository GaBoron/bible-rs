use crate::Chapter;

mod ch01;
mod ch02;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Titus",
        number: 1,
        title: "Titus and the task in Crete",
        verses: 16,
        run: ch01::run,
    },
    Chapter {
        book: "Titus",
        number: 2,
        title: "Instruction for the household",
        verses: 15,
        run: ch02::run,
    },
];
