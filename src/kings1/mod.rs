use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "1 Kings",
        number: 1,
        title: "Solomon is anointed at Gihon",
        verses: 53,
        run: ch01::run,
    },
    Chapter {
        book: "1 Kings",
        number: 2,
        title: "David dies and Solomon establishes his rule",
        verses: 46,
        run: ch02::run,
    },
];
