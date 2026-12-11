use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Nehemiah",
        number: 1,
        title: "Nehemiah hears the state of Jerusalem",
        verses: 11,
        run: ch01::run,
    },
    Chapter {
        book: "Nehemiah",
        number: 2,
        title: "Artaxerxes grants letters and Nehemiah inspects the wall",
        verses: 20,
        run: ch02::run,
    },
];
