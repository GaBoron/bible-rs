use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
mod ch03;
mod ch04;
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
    Chapter {
        book: "1 Chronicles",
        number: 3,
        title: "David's family and the descendants of the kings",
        verses: 24,
        run: ch03::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 4,
        title: "The families and settlements of Judah and Simeon",
        verses: 43,
        run: ch04::run,
    },
];
