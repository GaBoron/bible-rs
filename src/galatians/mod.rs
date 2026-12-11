use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Galatians",
        number: 1,
        title: "The greeting and Paul's account of his calling",
        verses: 24,
        run: ch01::run,
    },
    Chapter {
        book: "Galatians",
        number: 2,
        title: "Jerusalem and Antioch remembered",
        verses: 21,
        run: ch02::run,
    },
    Chapter {
        book: "Galatians",
        number: 3,
        title: "Foolish Galatians, who has bewitched you not to obey the truth…",
        verses: 29,
        run: ch03::run,
    },
];
