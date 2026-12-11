use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Haggai",
        number: 1,
        title: "Haggai calls the remnant back to the work",
        verses: 15,
        run: ch01::run,
    },
    Chapter {
        book: "Haggai",
        number: 2,
        title: "The words to the builders and the signet promise",
        verses: 23,
        run: ch02::run,
    },
];
