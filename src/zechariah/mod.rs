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
mod ch13;
mod ch14;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Zechariah",
        number: 1,
        title: "The summons to return and the horsemen",
        verses: 21,
        run: ch01::run,
    },
    Chapter {
        book: "Zechariah",
        number: 2,
        title: "I lifted up my eyes, and saw, and behold, a man…",
        verses: 13,
        run: ch02::run,
    },
    Chapter {
        book: "Zechariah",
        number: 3,
        title: "Joshua the high priest in the vision",
        verses: 10,
        run: ch03::run,
    },
    Chapter {
        book: "Zechariah",
        number: 4,
        title: "The lamp stand and the word to Zerubbabel",
        verses: 14,
        run: ch04::run,
    },
    Chapter {
        book: "Zechariah",
        number: 5,
        title: "Then again I lifted up my eyes and saw, and behold…",
        verses: 11,
        run: ch05::run,
    },
    Chapter {
        book: "Zechariah",
        number: 6,
        title: "The chariots and the crowning sign",
        verses: 15,
        run: ch06::run,
    },
    Chapter {
        book: "Zechariah",
        number: 7,
        title: "In the fourth year of King Darius, the LORD’s word came…",
        verses: 14,
        run: ch07::run,
    },
    Chapter {
        book: "Zechariah",
        number: 8,
        title: "The word of the LORD of Armies came to me.",
        verses: 23,
        run: ch08::run,
    },
    Chapter {
        book: "Zechariah",
        number: 9,
        title: "The humble king promised",
        verses: 17,
        run: ch09::run,
    },
    Chapter {
        book: "Zechariah",
        number: 10,
        title: "Ask of the LORD rain in the spring time, the LORD…",
        verses: 12,
        run: ch10::run,
    },
    Chapter {
        book: "Zechariah",
        number: 11,
        title: "Open your doors, Lebanon, that the fire may devour your cedars.",
        verses: 17,
        run: ch11::run,
    },
    Chapter {
        book: "Zechariah",
        number: 12,
        title: "A revelation of the LORD’s word concerning Israel: The LORD, who…",
        verses: 14,
        run: ch12::run,
    },
    Chapter {
        book: "Zechariah",
        number: 13,
        title: "“In that day there will be a fountain opened to David’s…",
        verses: 9,
        run: ch13::run,
    },
    Chapter {
        book: "Zechariah",
        number: 14,
        title: "The closing vision of the day of the LORD",
        verses: 21,
        run: ch14::run,
    },
];
