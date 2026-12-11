use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
mod ch03;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Song of Solomon",
        number: 1,
        title: "The Song of songs and the beloved's first speech",
        verses: 17,
        run: ch01::run,
    },
    Chapter {
        book: "Song of Solomon",
        number: 2,
        title: "Spring comes and the lover calls",
        verses: 17,
        run: ch02::run,
    },
    Chapter {
        book: "Song of Solomon",
        number: 3,
        title: "The search and the procession",
        verses: 11,
        run: ch03::run,
    },
];
