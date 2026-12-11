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

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Song of Solomon",
        number: 1,
        title: "The Song of songs and the beloved's first speech",
        verses: 17,
        run: ch01::run,
    },
    Chapter {
        book: "Song of Solomon",
        number: 2,
        title: "Spring comes and the lover calls",
        verses: 17,
        run: ch02::run,
    },
    Chapter {
        book: "Song of Solomon",
        number: 3,
        title: "The search and the procession",
        verses: 11,
        run: ch03::run,
    },
    Chapter {
        book: "Song of Solomon",
        number: 4,
        title: "The lover speaks of the garden",
        verses: 16,
        run: ch04::run,
    },
    Chapter {
        book: "Song of Solomon",
        number: 5,
        title: "The beloved searches for her lover",
        verses: 16,
        run: ch05::run,
    },
    Chapter {
        book: "Song of Solomon",
        number: 6,
        title: "The garden and the beloved",
        verses: 13,
        run: ch06::run,
    },
    Chapter {
        book: "Song of Solomon",
        number: 7,
        title: "The song of delight",
        verses: 13,
        run: ch07::run,
    },
    Chapter {
        book: "Song of Solomon",
        number: 8,
        title: "Love strong as death",
        verses: 14,
        run: ch08::run,
    },
];
