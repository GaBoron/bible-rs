use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "1 Chronicles",
        number: 1,
        title: "From Adam to the peoples descended from Esau",
        verses: 54,
        run: ch01::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 2,
        title: "Judah, Perez, and the household of Jesse",
        verses: 55,
        run: ch02::run,
    },
];
