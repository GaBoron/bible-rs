use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;
mod ch04;
mod ch05;
mod ch06;
mod ch07;
mod ch08;
mod ch09;
mod ch10;
mod ch11;
mod ch12;
mod ch13;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "2 Corinthians",
        number: 1,
        title: "Comfort in affliction",
        verses: 24,
        run: ch01::run,
    },
    Chapter {
        book: "2 Corinthians",
        number: 2,
        title: "But I determined this for myself, that I would not come…",
        verses: 17,
        run: ch02::run,
    },
    Chapter {
        book: "2 Corinthians",
        number: 3,
        title: "Are we beginning again to commend ourselves? Or do we need…",
        verses: 18,
        run: ch03::run,
    },
    Chapter {
        book: "2 Corinthians",
        number: 4,
        title: "Therefore, seeing we have this ministry, even as we obtained mercy…",
        verses: 18,
        run: ch04::run,
    },
    Chapter {
        book: "2 Corinthians",
        number: 5,
        title: "Reconciliation",
        verses: 21,
        run: ch05::run,
    },
    Chapter {
        book: "2 Corinthians",
        number: 6,
        title: "Working together, we entreat also that you do not receive the…",
        verses: 18,
        run: ch06::run,
    },
    Chapter {
        book: "2 Corinthians",
        number: 7,
        title: "Having therefore these promises, beloved, let’s cleanse ourselves from all defilement…",
        verses: 16,
        run: ch07::run,
    },
    Chapter {
        book: "2 Corinthians",
        number: 8,
        title: "The collection for the saints",
        verses: 24,
        run: ch08::run,
    },
    Chapter {
        book: "2 Corinthians",
        number: 9,
        title: "It is indeed unnecessary for me to write to you concerning…",
        verses: 15,
        run: ch09::run,
    },
    Chapter {
        book: "2 Corinthians",
        number: 10,
        title: "Now I Paul, myself, entreat you by the humility and gentleness…",
        verses: 18,
        run: ch10::run,
    },
    Chapter {
        book: "2 Corinthians",
        number: 11,
        title: "I wish that you would bear with me in a little…",
        verses: 33,
        run: ch11::run,
    },
    Chapter {
        book: "2 Corinthians",
        number: 12,
        title: "Visions and the thorn",
        verses: 21,
        run: ch12::run,
    },
    Chapter {
        book: "2 Corinthians",
        number: 13,
        title: "The closing appeal",
        verses: 14,
        run: ch13::run,
    },
];
