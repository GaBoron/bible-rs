use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
mod ch03;
mod ch04;
mod ch05;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Lamentations",
        number: 1,
        title: "The lonely city",
        verses: 22,
        run: ch01::run,
    },
    Chapter {
        book: "Lamentations",
        number: 2,
        title: "The fall of Zion",
        verses: 22,
        run: ch02::run,
    },
    Chapter {
        book: "Lamentations",
        number: 3,
        title: "Affliction, hope, and prayer",
        verses: 66,
        run: ch03::run,
    },
    Chapter {
        book: "Lamentations",
        number: 4,
        title: "Zion's former splendor and present grief",
        verses: 22,
        run: ch04::run,
    },
    Chapter {
        book: "Lamentations",
        number: 5,
        title: "Remember what has come upon us",
        verses: 22,
        run: ch05::run,
    },
];
