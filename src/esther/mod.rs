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
        book: "Esther",
        number: 1,
        title: "Vashti refuses the summons",
        verses: 22,
        run: ch01::run,
    },
    Chapter {
        book: "Esther",
        number: 2,
        title: "Esther becomes queen and Mordecai warns the king",
        verses: 23,
        run: ch02::run,
    },
    Chapter {
        book: "Esther",
        number: 3,
        title: "Haman's decree is issued",
        verses: 15,
        run: ch03::run,
    },
    Chapter {
        book: "Esther",
        number: 4,
        title: "Mordecai appeals to Esther",
        verses: 17,
        run: ch04::run,
    },
    Chapter {
        book: "Esther",
        number: 5,
        title: "Esther enters the court and invites the king",
        verses: 14,
        run: ch05::run,
    },
    Chapter {
        book: "Esther",
        number: 6,
        title: "The court record brings honor to Mordecai",
        verses: 14,
        run: ch06::run,
    },
    Chapter {
        book: "Esther",
        number: 7,
        title: "Esther identifies Haman at the banquet",
        verses: 10,
        run: ch07::run,
    },
    Chapter {
        book: "Esther",
        number: 8,
        title: "The sealed counter-decree goes out",
        verses: 17,
        run: ch08::run,
    },
    Chapter {
        book: "Esther",
        number: 9,
        title: "The days of Purim are established",
        verses: 32,
        run: ch09::run,
    },
    Chapter {
        book: "Esther",
        number: 10,
        title: "Mordecai is second to Ahasuerus",
        verses: 3,
        run: ch10::run,
    },
];
