use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;
mod ch04;
mod ch05;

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
    Chapter {
        book: "1 Peter",
        number: 4,
        title: "Service and trials",
        verses: 19,
        run: ch04::run,
    },
    Chapter {
        book: "1 Peter",
        number: 5,
        title: "The elders and the closing greeting",
        verses: 14,
        run: ch05::run,
    },
];
