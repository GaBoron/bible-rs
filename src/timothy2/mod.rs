use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;
mod ch04;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "2 Timothy",
        number: 1,
        title: "The gift and the charge",
        verses: 18,
        run: ch01::run,
    },
    Chapter {
        book: "2 Timothy",
        number: 2,
        title: "You therefore, my child, be strengthened in the grace that is…",
        verses: 26,
        run: ch02::run,
    },
    Chapter {
        book: "2 Timothy",
        number: 3,
        title: "Scripture and endurance",
        verses: 17,
        run: ch03::run,
    },
    Chapter {
        book: "2 Timothy",
        number: 4,
        title: "The final charge and greetings",
        verses: 22,
        run: ch04::run,
    },
];
