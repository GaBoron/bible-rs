use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Hosea",
        number: 1,
        title: "Hosea and Gomer's children",
        verses: 11,
        run: ch01::run,
    },
    Chapter {
        book: "Hosea",
        number: 2,
        title: "“Say to your brothers, ‘My people!’ and to your sisters, ‘My…",
        verses: 23,
        run: ch02::run,
    },
];
