use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Ezra",
        number: 1,
        title: "The decree of Cyrus and the returned vessels",
        verses: 11,
        run: ch01::run,
    },
    Chapter {
        book: "Ezra",
        number: 2,
        title: "The register of the first return",
        verses: 70,
        run: ch02::run,
    },
];
