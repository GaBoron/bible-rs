use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;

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
];
