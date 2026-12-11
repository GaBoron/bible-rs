use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Jeremiah",
        number: 1,
        title: "Jeremiah is called",
        verses: 19,
        run: ch01::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 2,
        title: "The LORD’s word came to me, saying",
        verses: 37,
        run: ch02::run,
    },
];
