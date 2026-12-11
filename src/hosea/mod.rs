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
mod ch11;
mod ch12;
mod ch13;
mod ch14;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Hosea",
        number: 1,
        title: "Hosea and Gomer's children",
        verses: 11,
        run: ch01::run,
    },
    Chapter {
        book: "Hosea",
        number: 2,
        title: "“Say to your brothers, ‘My people!’ and to your sisters, ‘My…",
        verses: 23,
        run: ch02::run,
    },
    Chapter {
        book: "Hosea",
        number: 3,
        title: "The silver and barley and the sign of waiting",
        verses: 5,
        run: ch03::run,
    },
    Chapter {
        book: "Hosea",
        number: 4,
        title: "Hear the LORD’s word, you children of Israel, for the LORD…",
        verses: 19,
        run: ch04::run,
    },
    Chapter {
        book: "Hosea",
        number: 5,
        title: "“Listen to this, you priests! Listen, house of Israel, and give…",
        verses: 15,
        run: ch05::run,
    },
    Chapter {
        book: "Hosea",
        number: 6,
        title: "“Come! Let’s return to the LORD; for he has torn us…",
        verses: 11,
        run: ch06::run,
    },
    Chapter {
        book: "Hosea",
        number: 7,
        title: "When I would heal Israel, then the iniquity of Ephraim is…",
        verses: 16,
        run: ch07::run,
    },
    Chapter {
        book: "Hosea",
        number: 8,
        title: "“Put the trumpet to your lips! Something like an eagle is…",
        verses: 14,
        run: ch08::run,
    },
    Chapter {
        book: "Hosea",
        number: 9,
        title: "Don’t rejoice, Israel, to jubilation like the nations; for you were…",
        verses: 17,
        run: ch09::run,
    },
    Chapter {
        book: "Hosea",
        number: 10,
        title: "Israel is a luxuriant vine that produces his fruit. According to…",
        verses: 15,
        run: ch10::run,
    },
    Chapter {
        book: "Hosea",
        number: 11,
        title: "Israel called out of Egypt",
        verses: 12,
        run: ch11::run,
    },
    Chapter {
        book: "Hosea",
        number: 12,
        title: "Ephraim feeds on wind, and chases the east wind. He continually…",
        verses: 14,
        run: ch12::run,
    },
    Chapter {
        book: "Hosea",
        number: 13,
        title: "When Ephraim spoke, there was trembling. He exalted himself in Israel…",
        verses: 16,
        run: ch13::run,
    },
    Chapter {
        book: "Hosea",
        number: 14,
        title: "A call to return",
        verses: 9,
        run: ch14::run,
    },
];
