use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
mod ch03;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Jonah",
        number: 1,
        title: "Jonah flees and is swallowed",
        verses: 17,
        run: ch01::run,
    },
    Chapter {
        book: "Jonah",
        number: 2,
        title: "Jonah prays and is returned to land",
        verses: 10,
        run: ch02::run,
    },
    Chapter {
        book: "Jonah",
        number: 3,
        title: "Nineveh hears the warning and turns",
        verses: 10,
        run: ch03::run,
    },
];
