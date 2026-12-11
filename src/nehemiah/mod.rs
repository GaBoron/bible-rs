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
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Nehemiah",
        number: 1,
        title: "Nehemiah hears the state of Jerusalem",
        verses: 11,
        run: ch01::run,
    },
    Chapter {
        book: "Nehemiah",
        number: 2,
        title: "Artaxerxes grants letters and Nehemiah inspects the wall",
        verses: 20,
        run: ch02::run,
    },
    Chapter {
        book: "Nehemiah",
        number: 3,
        title: "The builders and the gates",
        verses: 32,
        run: ch03::run,
    },
    Chapter {
        book: "Nehemiah",
        number: 4,
        title: "The wall work continues under opposition",
        verses: 23,
        run: ch04::run,
    },
    Chapter {
        book: "Nehemiah",
        number: 5,
        title: "Fields and debts are to be restored",
        verses: 19,
        run: ch05::run,
    },
    Chapter {
        book: "Nehemiah",
        number: 6,
        title: "The wall is finished in fifty-two days",
        verses: 19,
        run: ch06::run,
    },
    Chapter {
        book: "Nehemiah",
        number: 7,
        title: "Jerusalem's officers and the register of the return",
        verses: 73,
        run: ch07::run,
    },
    Chapter {
        book: "Nehemiah",
        number: 8,
        title: "Ezra reads the law in the public square",
        verses: 18,
        run: ch08::run,
    },
    Chapter {
        book: "Nehemiah",
        number: 9,
        title: "Confession and a written covenant",
        verses: 38,
        run: ch09::run,
    },
    Chapter {
        book: "Nehemiah",
        number: 10,
        title: "The signers and their commitments",
        verses: 39,
        run: ch10::run,
    },
    Chapter {
        book: "Nehemiah",
        number: 11,
        title: "The inhabitants of Jerusalem and Judah",
        verses: 36,
        run: ch11::run,
    },
    Chapter {
        book: "Nehemiah",
        number: 12,
        title: "Dedication of the wall and provision for the stores",
        verses: 47,
        run: ch12::run,
    },
    Chapter {
        book: "Nehemiah",
        number: 13,
        title: "The temple rooms and the Sabbath reforms",
        verses: 31,
        run: ch13::run,
    },
];
