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
        book: "1 Corinthians",
        number: 1,
        title: "The greeting and the divisions at Corinth",
        verses: 31,
        run: ch01::run,
    },
    Chapter {
        book: "1 Corinthians",
        number: 2,
        title: "When I came to you, brothers, I didn’t come with excellence…",
        verses: 16,
        run: ch02::run,
    },
    Chapter {
        book: "1 Corinthians",
        number: 3,
        title: "Brothers, I couldn’t speak to you as to spiritual, but as…",
        verses: 23,
        run: ch03::run,
    },
    Chapter {
        book: "1 Corinthians",
        number: 4,
        title: "So let a man think of us as Christ’s servants and…",
        verses: 21,
        run: ch04::run,
    },
    Chapter {
        book: "1 Corinthians",
        number: 5,
        title: "It is actually reported that there is sexual immorality among you…",
        verses: 13,
        run: ch05::run,
    },
    Chapter {
        book: "1 Corinthians",
        number: 6,
        title: "Dare any of you, having a matter against his neighbor, go…",
        verses: 20,
        run: ch06::run,
    },
    Chapter {
        book: "1 Corinthians",
        number: 7,
        title: "Now concerning the things about which you wrote to me: it…",
        verses: 40,
        run: ch07::run,
    },
    Chapter {
        book: "1 Corinthians",
        number: 8,
        title: "Now concerning things sacrificed to idols: We know that we all…",
        verses: 13,
        run: ch08::run,
    },
    Chapter {
        book: "1 Corinthians",
        number: 9,
        title: "Am I not free? Am I not an apostle? Haven’t I…",
        verses: 27,
        run: ch09::run,
    },
    Chapter {
        book: "1 Corinthians",
        number: 10,
        title: "Now I would not have you ignorant, brothers, that our fathers…",
        verses: 33,
        run: ch10::run,
    },
    Chapter {
        book: "1 Corinthians",
        number: 11,
        title: "The assembly and the supper",
        verses: 34,
        run: ch11::run,
    },
    Chapter {
        book: "1 Corinthians",
        number: 12,
        title: "Many members and one body",
        verses: 31,
        run: ch12::run,
    },
    Chapter {
        book: "1 Corinthians",
        number: 13,
        title: "The way of love",
        verses: 13,
        run: ch13::run,
    },
    Chapter {
        book: "1 Corinthians",
        number: 14,
        title: "Follow after love and earnestly desire spiritual gifts, but especially that…",
        verses: 40,
        run: ch14::run,
    },
    Chapter {
        book: "1 Corinthians",
        number: 15,
        title: "The resurrection",
        verses: 58,
        run: ch15::run,
    },
    Chapter {
        book: "1 Corinthians",
        number: 16,
        title: "The collection and the greetings",
        verses: 24,
        run: ch16::run,
    },
];
