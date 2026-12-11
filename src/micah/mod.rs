use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
mod ch03;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Micah",
        number: 1,
        title: "The word concerning Samaria and Jerusalem",
        verses: 16,
        run: ch01::run,
    },
    Chapter {
        book: "Micah",
        number: 2,
        title: "Woe to those who devise iniquity and work evil on their…",
        verses: 13,
        run: ch02::run,
    },
    Chapter {
        book: "Micah",
        number: 3,
        title: "I said, “Please listen, you heads of Jacob, and rulers of…",
        verses: 12,
        run: ch03::run,
    },
];
