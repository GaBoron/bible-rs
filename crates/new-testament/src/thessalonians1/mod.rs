use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;
mod ch04;
mod ch05;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "1 Thessalonians",
        number: 1,
        title: "Thanksgiving for the assembly",
        verses: 10,
        run: ch01::run,
    },
    Chapter {
        book: "1 Thessalonians",
        number: 2,
        title: "For you yourselves know, brothers, our visit to you wasn’t in…",
        verses: 20,
        run: ch02::run,
    },
    Chapter {
        book: "1 Thessalonians",
        number: 3,
        title: "Therefore when we couldn’t stand it any longer, we thought it…",
        verses: 13,
        run: ch03::run,
    },
    Chapter {
        book: "1 Thessalonians",
        number: 4,
        title: "Encouragement concerning those who sleep",
        verses: 18,
        run: ch04::run,
    },
    Chapter {
        book: "1 Thessalonians",
        number: 5,
        title: "The day of the Lord and the final exhortation",
        verses: 28,
        run: ch05::run,
    },
];
