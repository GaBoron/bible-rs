use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Joshua",
        number: 1,
        title: "Joshua receives the charge to cross",
        verses: 18,
        run: ch01::run,
    },
    Chapter {
        book: "Joshua",
        number: 2,
        title: "Rahab binds the scarlet line",
        verses: 24,
        run: ch02::run,
    },
];
