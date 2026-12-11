use crate::Chapter;

mod ch01;
mod ch02;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Colossians",
        number: 1,
        title: "Thanksgiving and the image of the invisible God",
        verses: 29,
        run: ch01::run,
    },
    Chapter {
        book: "Colossians",
        number: 2,
        title: "For I desire to have you know how greatly I struggle…",
        verses: 23,
        run: ch02::run,
    },
];
