use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
mod ch03;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Zephaniah",
        number: 1,
        title: "The day of the LORD",
        verses: 18,
        run: ch01::run,
    },
    Chapter {
        book: "Zephaniah",
        number: 2,
        title: "Warnings to Judah and the nations",
        verses: 15,
        run: ch02::run,
    },
    Chapter {
        book: "Zephaniah",
        number: 3,
        title: "Jerusalem's judgment and promised return",
        verses: 20,
        run: ch03::run,
    },
];
