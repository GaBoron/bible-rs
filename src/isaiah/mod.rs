use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Isaiah",
        number: 1,
        title: "The vision concerning Judah and Jerusalem",
        verses: 31,
        run: ch01::run,
    },
    Chapter {
        book: "Isaiah",
        number: 2,
        title: "This is what Isaiah the son of Amoz saw concerning Judah…",
        verses: 22,
        run: ch02::run,
    },
];
