use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Daniel",
        number: 1,
        title: "The four youths in Babylon",
        verses: 21,
        run: ch01::run,
    },
    Chapter {
        book: "Daniel",
        number: 2,
        title: "The dream and Daniel's appointment",
        verses: 49,
        run: ch02::run,
    },
];
