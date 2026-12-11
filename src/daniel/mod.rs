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
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Daniel",
        number: 1,
        title: "The four youths in Babylon",
        verses: 21,
        run: ch01::run,
    },
    Chapter {
        book: "Daniel",
        number: 2,
        title: "The dream and Daniel's appointment",
        verses: 49,
        run: ch02::run,
    },
    Chapter {
        book: "Daniel",
        number: 3,
        title: "The three companions are delivered",
        verses: 30,
        run: ch03::run,
    },
    Chapter {
        book: "Daniel",
        number: 4,
        title: "Nebuchadnezzar recounts his abasement and recovery",
        verses: 37,
        run: ch04::run,
    },
    Chapter {
        book: "Daniel",
        number: 5,
        title: "Belshazzar's feast and the writing",
        verses: 31,
        run: ch05::run,
    },
    Chapter {
        book: "Daniel",
        number: 6,
        title: "Daniel survives the lions' den",
        verses: 28,
        run: ch06::run,
    },
    Chapter {
        book: "Daniel",
        number: 7,
        title: "The vision of the four beasts",
        verses: 28,
        run: ch07::run,
    },
    Chapter {
        book: "Daniel",
        number: 8,
        title: "The vision of the ram and the goat",
        verses: 27,
        run: ch08::run,
    },
    Chapter {
        book: "Daniel",
        number: 9,
        title: "Daniel prays over Jeremiah's written years",
        verses: 27,
        run: ch09::run,
    },
    Chapter {
        book: "Daniel",
        number: 10,
        title: "Daniel's vision by the river",
        verses: 21,
        run: ch10::run,
    },
    Chapter {
        book: "Daniel",
        number: 11,
        title: "The kings in the vision",
        verses: 45,
        run: ch11::run,
    },
    Chapter {
        book: "Daniel",
        number: 12,
        title: "The closing promise and the sealed words",
        verses: 13,
        run: ch12::run,
    },
];
