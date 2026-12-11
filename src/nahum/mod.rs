use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Nahum",
        number: 1,
        title: "The oracle concerning Nineveh",
        verses: 15,
        run: ch01::run,
    },
    Chapter {
        book: "Nahum",
        number: 2,
        title: "The fall of Nineveh described",
        verses: 13,
        run: ch02::run,
    },
];
