use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;
mod ch04;
mod ch05;
mod ch06;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Ephesians",
        number: 1,
        title: "Blessing and thanksgiving",
        verses: 23,
        run: ch01::run,
    },
    Chapter {
        book: "Ephesians",
        number: 2,
        title: "One household",
        verses: 22,
        run: ch02::run,
    },
    Chapter {
        book: "Ephesians",
        number: 3,
        title: "For this cause I, Paul, am the prisoner of Christ Jesus…",
        verses: 21,
        run: ch03::run,
    },
    Chapter {
        book: "Ephesians",
        number: 4,
        title: "Unity and the gifts",
        verses: 32,
        run: ch04::run,
    },
    Chapter {
        book: "Ephesians",
        number: 5,
        title: "Be therefore imitators of God, as beloved children.",
        verses: 33,
        run: ch05::run,
    },
    Chapter {
        book: "Ephesians",
        number: 6,
        title: "The armor and the final greetings",
        verses: 24,
        run: ch06::run,
    },
];
