use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;
mod ch04;
mod ch05;
mod ch06;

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
    Chapter {
        book: "1 Timothy",
        number: 5,
        title: "Don’t rebuke an older man, but exhort him as a father…",
        verses: 25,
        run: ch05::run,
    },
    Chapter {
        book: "1 Timothy",
        number: 6,
        title: "Contentment and the charge concerning wealth",
        verses: 21,
        run: ch06::run,
    },
];
