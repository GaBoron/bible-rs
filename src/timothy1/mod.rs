use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;
mod ch04;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "1 Timothy",
        number: 1,
        title: "The charge to Timothy",
        verses: 20,
        run: ch01::run,
    },
    Chapter {
        book: "1 Timothy",
        number: 2,
        title: "I exhort therefore, first of all, that petitions, prayers, intercessions, and…",
        verses: 15,
        run: ch02::run,
    },
    Chapter {
        book: "1 Timothy",
        number: 3,
        title: "Overseers and servants",
        verses: 16,
        run: ch03::run,
    },
    Chapter {
        book: "1 Timothy",
        number: 4,
        title: "But the Spirit says expressly that in later times some will…",
        verses: 16,
        run: ch04::run,
    },
];
