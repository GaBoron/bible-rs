use crate::Chapter;

mod ch01;
mod ch02;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "2 Thessalonians",
        number: 1,
        title: "Thanksgiving amid hardships",
        verses: 12,
        run: ch01::run,
    },
    Chapter {
        book: "2 Thessalonians",
        number: 2,
        title: "The coming and the warning",
        verses: 17,
        run: ch02::run,
    },
];
