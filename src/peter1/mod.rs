use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "1 Peter",
        number: 1,
        title: "Hope in exile",
        verses: 25,
        run: ch01::run,
    },
    Chapter {
        book: "1 Peter",
        number: 2,
        title: "Living stones",
        verses: 25,
        run: ch02::run,
    },
    Chapter {
        book: "1 Peter",
        number: 3,
        title: "Conduct and suffering",
        verses: 22,
        run: ch03::run,
    },
];
