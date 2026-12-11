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
mod ch14;
mod ch15;
mod ch16;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Romans",
        number: 1,
        title: "Paul's greeting to Rome",
        verses: 32,
        run: ch01::run,
    },
    Chapter {
        book: "Romans",
        number: 2,
        title: "Therefore you are without excuse, O man, whoever you are who…",
        verses: 29,
        run: ch02::run,
    },
    Chapter {
        book: "Romans",
        number: 3,
        title: "Then what advantage does the Jew have? Or what is the…",
        verses: 31,
        run: ch03::run,
    },
    Chapter {
        book: "Romans",
        number: 4,
        title: "What then will we say that Abraham, our forefather, has found…",
        verses: 25,
        run: ch04::run,
    },
    Chapter {
        book: "Romans",
        number: 5,
        title: "Being therefore justified by faith, we have peace with God through…",
        verses: 21,
        run: ch05::run,
    },
    Chapter {
        book: "Romans",
        number: 6,
        title: "What shall we say then? Shall we continue in sin, that…",
        verses: 23,
        run: ch06::run,
    },
    Chapter {
        book: "Romans",
        number: 7,
        title: "Or don’t you know, brothers (for I speak to men who…",
        verses: 25,
        run: ch07::run,
    },
    Chapter {
        book: "Romans",
        number: 8,
        title: "Life in the Spirit",
        verses: 39,
        run: ch08::run,
    },
    Chapter {
        book: "Romans",
        number: 9,
        title: "I tell the truth in Christ. I am not lying, my…",
        verses: 33,
        run: ch09::run,
    },
    Chapter {
        book: "Romans",
        number: 10,
        title: "Brothers, my heart’s desire and my prayer to God is for…",
        verses: 21,
        run: ch10::run,
    },
    Chapter {
        book: "Romans",
        number: 11,
        title: "I ask then, did God reject his people? May it never…",
        verses: 36,
        run: ch11::run,
    },
    Chapter {
        book: "Romans",
        number: 12,
        title: "The living sacrifice and mutual service",
        verses: 21,
        run: ch12::run,
    },
    Chapter {
        book: "Romans",
        number: 13,
        title: "Let every soul be in subjection to the higher authorities, for…",
        verses: 14,
        run: ch13::run,
    },
    Chapter {
        book: "Romans",
        number: 14,
        title: "Now accept one who is weak in faith, but not for…",
        verses: 26,
        run: ch14::run,
    },
    Chapter {
        book: "Romans",
        number: 15,
        title: "Now we who are strong ought to bear the weaknesses of…",
        verses: 33,
        run: ch15::run,
    },
    Chapter {
        book: "Romans",
        number: 16,
        title: "Phoebe and the greetings",
        verses: 25,
        run: ch16::run,
    },
];
