use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
mod ch03;
mod ch04;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Ezekiel",
        number: 1,
        title: "The vision by the Chebar",
        verses: 28,
        run: ch01::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 2,
        title: "The prophet is sent",
        verses: 10,
        run: ch02::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 3,
        title: "The scroll and the watchman's charge",
        verses: 27,
        run: ch03::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 4,
        title: "“You also, son of man, take a tile, and lay it…",
        verses: 17,
        run: ch04::run,
    },
];
