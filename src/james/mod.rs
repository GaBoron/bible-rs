use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;
mod ch04;
mod ch05;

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
    Chapter {
        book: "James",
        number: 3,
        title: "The tongue and wisdom",
        verses: 18,
        run: ch03::run,
    },
    Chapter {
        book: "James",
        number: 4,
        title: "Humility and tomorrow",
        verses: 17,
        run: ch04::run,
    },
    Chapter {
        book: "James",
        number: 5,
        title: "Patience and prayer",
        verses: 20,
        run: ch05::run,
    },
];
