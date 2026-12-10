use crate::Chapter;
mod ch01;
mod ch02;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Exodus",
        number: 1,
        title: "Egypt oppresses the Israelites",
        verses: 22,
        run: ch01::run,
    },
    Chapter {
        book: "Exodus",
        number: 2,
        title: "Moses is spared and flees to Midian",
        verses: 25,
        run: ch02::run,
    },
];
