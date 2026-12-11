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
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Amos",
        number: 1,
        title: "The words of Amos and the neighboring nations",
        verses: 15,
        run: ch01::run,
    },
    Chapter {
        book: "Amos",
        number: 2,
        title: "The LORD says: “For three transgressions of Moab, yes, for four…",
        verses: 16,
        run: ch02::run,
    },
    Chapter {
        book: "Amos",
        number: 3,
        title: "Hear this word that the LORD has spoken against you, children…",
        verses: 15,
        run: ch03::run,
    },
    Chapter {
        book: "Amos",
        number: 4,
        title: "Listen to this word, you cows of Bashan, who are on…",
        verses: 13,
        run: ch04::run,
    },
    Chapter {
        book: "Amos",
        number: 5,
        title: "Listen to this word which I take up for a lamentation…",
        verses: 27,
        run: ch05::run,
    },
    Chapter {
        book: "Amos",
        number: 6,
        title: "Woe to those who are at ease in Zion, and to…",
        verses: 14,
        run: ch06::run,
    },
    Chapter {
        book: "Amos",
        number: 7,
        title: "The visions and Amaziah's opposition",
        verses: 17,
        run: ch07::run,
    },
    Chapter {
        book: "Amos",
        number: 8,
        title: "The basket of summer fruit",
        verses: 14,
        run: ch08::run,
    },
    Chapter {
        book: "Amos",
        number: 9,
        title: "The last vision and the promise of restoration",
        verses: 15,
        run: ch09::run,
    },
];
