use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;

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
    Chapter {
        book: "Titus",
        number: 3,
        title: "Good works and closing instructions",
        verses: 15,
        run: ch03::run,
    },
];
