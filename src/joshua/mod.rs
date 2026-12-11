use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
mod ch03;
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
    Chapter {
        book: "Joshua",
        number: 3,
        title: "Israel crosses the Jordan",
        verses: 17,
        run: ch03::run,
    },
];
