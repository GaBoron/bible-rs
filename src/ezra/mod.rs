use crate::Chapter;
use crate::leviticus::trace_verses;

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
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Ezra",
        number: 1,
        title: "The decree of Cyrus and the returned vessels",
        verses: 11,
        run: ch01::run,
    },
    Chapter {
        book: "Ezra",
        number: 2,
        title: "The register of the first return",
        verses: 70,
        run: ch02::run,
    },
    Chapter {
        book: "Ezra",
        number: 3,
        title: "The altar and the second temple foundation",
        verses: 13,
        run: ch03::run,
    },
    Chapter {
        book: "Ezra",
        number: 4,
        title: "Opposition and a halt to the work",
        verses: 24,
        run: ch04::run,
    },
    Chapter {
        book: "Ezra",
        number: 5,
        title: "The prophets encourage work to resume",
        verses: 17,
        run: ch05::run,
    },
    Chapter {
        book: "Ezra",
        number: 6,
        title: "Darius confirms the decree and the house is dedicated",
        verses: 22,
        run: ch06::run,
    },
    Chapter {
        book: "Ezra",
        number: 7,
        title: "Ezra comes to Jerusalem",
        verses: 28,
        run: ch07::run,
    },
    Chapter {
        book: "Ezra",
        number: 8,
        title: "The goods entrusted at Ahava reach the temple",
        verses: 36,
        run: ch08::run,
    },
    Chapter {
        book: "Ezra",
        number: 9,
        title: "Ezra prays over the marriages",
        verses: 15,
        run: ch09::run,
    },
    Chapter {
        book: "Ezra",
        number: 10,
        title: "The covenant and examination of the households",
        verses: 44,
        run: ch10::run,
    },
];
