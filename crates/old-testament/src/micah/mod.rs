use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
mod ch03;
mod ch04;
mod ch05;
mod ch06;
mod ch07;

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
    Chapter {
        book: "Micah",
        number: 4,
        title: "The mountain and the peace of nations",
        verses: 13,
        run: ch04::run,
    },
    Chapter {
        book: "Micah",
        number: 5,
        title: "Bethlehem and the promised ruler",
        verses: 15,
        run: ch05::run,
    },
    Chapter {
        book: "Micah",
        number: 6,
        title: "The case brought before the mountains",
        verses: 16,
        run: ch06::run,
    },
    Chapter {
        book: "Micah",
        number: 7,
        title: "Pardon and faithfulness",
        verses: 20,
        run: ch07::run,
    },
];
