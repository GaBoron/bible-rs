use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;
mod ch04;
mod ch05;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "1 John",
        number: 1,
        title: "The word of life and fellowship",
        verses: 10,
        run: ch01::run,
    },
    Chapter {
        book: "1 John",
        number: 2,
        title: "Walking in light and love",
        verses: 29,
        run: ch02::run,
    },
    Chapter {
        book: "1 John",
        number: 3,
        title: "Children of God",
        verses: 24,
        run: ch03::run,
    },
    Chapter {
        book: "1 John",
        number: 4,
        title: "Testing the spirits and loving",
        verses: 21,
        run: ch04::run,
    },
    Chapter {
        book: "1 John",
        number: 5,
        title: "Witness and assurance",
        verses: 21,
        run: ch05::run,
    },
];
