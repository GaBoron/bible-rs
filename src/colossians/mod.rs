use crate::Chapter;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Colossians",
    number: 1,
    title: "Thanksgiving and the image of the invisible God",
    verses: 29,
    run: ch01::run,
}];
