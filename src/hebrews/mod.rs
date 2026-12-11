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
        book: "Hebrews",
        number: 1,
        title: "The Son and the angels",
        verses: 14,
        run: ch01::run,
    },
    Chapter {
        book: "Hebrews",
        number: 2,
        title: "Therefore we ought to pay greater attention to the things that…",
        verses: 18,
        run: ch02::run,
    },
    Chapter {
        book: "Hebrews",
        number: 3,
        title: "Moses and the faithful house",
        verses: 19,
        run: ch03::run,
    },
    Chapter {
        book: "Hebrews",
        number: 4,
        title: "Let’s fear therefore, lest perhaps anyone of you should seem to…",
        verses: 16,
        run: ch04::run,
    },
    Chapter {
        book: "Hebrews",
        number: 5,
        title: "For every high priest, being taken from among men, is appointed…",
        verses: 14,
        run: ch05::run,
    },
    Chapter {
        book: "Hebrews",
        number: 6,
        title: "Therefore leaving the teaching of the first principles of Christ, let’s…",
        verses: 20,
        run: ch06::run,
    },
    Chapter {
        book: "Hebrews",
        number: 7,
        title: "The priesthood and Melchizedek",
        verses: 28,
        run: ch07::run,
    },
    Chapter {
        book: "Hebrews",
        number: 8,
        title: "Now in the things which we are saying, the main point…",
        verses: 13,
        run: ch08::run,
    },
    Chapter {
        book: "Hebrews",
        number: 9,
        title: "Now indeed even the first covenant had ordinances of divine service…",
        verses: 28,
        run: ch09::run,
    },
    Chapter {
        book: "Hebrews",
        number: 10,
        title: "For the law, having a shadow of the good to come…",
        verses: 39,
        run: ch10::run,
    },
    Chapter {
        book: "Hebrews",
        number: 11,
        title: "Witnesses of faith",
        verses: 40,
        run: ch11::run,
    },
    Chapter {
        book: "Hebrews",
        number: 12,
        title: "Endurance and discipline",
        verses: 29,
        run: ch12::run,
    },
    Chapter {
        book: "Hebrews",
        number: 13,
        title: "Exhortations and blessing",
        verses: 25,
        run: ch13::run,
    },
];
