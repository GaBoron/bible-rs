use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;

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
    Chapter {
        book: "2 Thessalonians",
        number: 3,
        title: "Prayer and quiet work",
        verses: 18,
        run: ch03::run,
    },
];
