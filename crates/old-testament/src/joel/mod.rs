use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
mod ch03;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Joel",
        number: 1,
        title: "The locusts and the call to lament",
        verses: 20,
        run: ch01::run,
    },
    Chapter {
        book: "Joel",
        number: 2,
        title: "The approaching day and promise of the Spirit",
        verses: 32,
        run: ch02::run,
    },
    Chapter {
        book: "Joel",
        number: 3,
        title: "The valley and the restoration of Judah",
        verses: 21,
        run: ch03::run,
    },
];
