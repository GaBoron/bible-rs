use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Esther",
        number: 1,
        title: "Vashti refuses the summons",
        verses: 22,
        run: ch01::run,
    },
    Chapter {
        book: "Esther",
        number: 2,
        title: "Esther becomes queen and Mordecai warns the king",
        verses: 23,
        run: ch02::run,
    },
];
