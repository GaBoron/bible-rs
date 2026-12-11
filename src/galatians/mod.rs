use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;
mod ch04;
mod ch05;
mod ch06;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Galatians",
        number: 1,
        title: "The greeting and Paul's account of his calling",
        verses: 24,
        run: ch01::run,
    },
    Chapter {
        book: "Galatians",
        number: 2,
        title: "Jerusalem and Antioch remembered",
        verses: 21,
        run: ch02::run,
    },
    Chapter {
        book: "Galatians",
        number: 3,
        title: "Foolish Galatians, who has bewitched you not to obey the truth…",
        verses: 29,
        run: ch03::run,
    },
    Chapter {
        book: "Galatians",
        number: 4,
        title: "But I say that so long as the heir is a…",
        verses: 31,
        run: ch04::run,
    },
    Chapter {
        book: "Galatians",
        number: 5,
        title: "Freedom and the fruit of the Spirit",
        verses: 26,
        run: ch05::run,
    },
    Chapter {
        book: "Galatians",
        number: 6,
        title: "Bear one another's burdens",
        verses: 18,
        run: ch06::run,
    },
];
