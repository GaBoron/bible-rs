use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Job",
        number: 1,
        title: "Job of Uz and the four messages",
        verses: 22,
        run: ch01::run,
    },
    Chapter {
        book: "Job",
        number: 2,
        title: "Job's affliction and the friends' silence",
        verses: 13,
        run: ch02::run,
    },
];
