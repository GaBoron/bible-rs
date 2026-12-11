use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
mod ch03;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Malachi",
        number: 1,
        title: "The opening oracle",
        verses: 14,
        run: ch01::run,
    },
    Chapter {
        book: "Malachi",
        number: 2,
        title: "The priests and the covenant",
        verses: 17,
        run: ch02::run,
    },
    Chapter {
        book: "Malachi",
        number: 3,
        title: "The messenger and the day of testing",
        verses: 18,
        run: ch03::run,
    },
];
