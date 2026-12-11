use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
mod ch03;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Deuteronomy",
        number: 1,
        title: "Moses opens the wilderness account in the fortieth year",
        verses: 46,
        run: ch01::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 2,
        title: "The road around Seir and the encounter with Sihon",
        verses: 37,
        run: ch02::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 3,
        title: "Bashan and Gilead are remembered, not conquered again",
        verses: 29,
        run: ch03::run,
    },
];
