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
mod ch15;
mod ch16;
mod ch17;
mod ch18;
mod ch19;
mod ch20;
mod ch21;
mod ch22;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "1 Kings",
        number: 1,
        title: "Solomon is anointed at Gihon",
        verses: 53,
        run: ch01::run,
    },
    Chapter {
        book: "1 Kings",
        number: 2,
        title: "David dies and Solomon establishes his rule",
        verses: 46,
        run: ch02::run,
    },
    Chapter {
        book: "1 Kings",
        number: 3,
        title: "Solomon asks for discernment and judges a case",
        verses: 28,
        run: ch03::run,
    },
    Chapter {
        book: "1 Kings",
        number: 4,
        title: "The officers and provisions of the kingdom",
        verses: 34,
        run: ch04::run,
    },
    Chapter {
        book: "1 Kings",
        number: 5,
        title: "Solomon and Hiram make a treaty",
        verses: 18,
        run: ch05::run,
    },
    Chapter {
        book: "1 Kings",
        number: 6,
        title: "The house of the LORD is built",
        verses: 38,
        run: ch06::run,
    },
    Chapter {
        book: "1 Kings",
        number: 7,
        title: "The palace and the temple furnishings",
        verses: 51,
        run: ch07::run,
    },
    Chapter {
        book: "1 Kings",
        number: 8,
        title: "The Ark enters the temple",
        verses: 66,
        run: ch08::run,
    },
    Chapter {
        book: "1 Kings",
        number: 9,
        title: "The LORD answers Solomon after the dedication",
        verses: 28,
        run: ch09::run,
    },
    Chapter {
        book: "1 Kings",
        number: 10,
        title: "The queen of Sheba sees Solomon's kingdom",
        verses: 29,
        run: ch10::run,
    },
    Chapter {
        book: "1 Kings",
        number: 11,
        title: "Solomon turns away and hears of the coming division",
        verses: 43,
        run: ch11::run,
    },
    Chapter {
        book: "1 Kings",
        number: 12,
        title: "Rehoboam refuses the elders and Israel divides",
        verses: 33,
        run: ch12::run,
    },
    Chapter {
        book: "1 Kings",
        number: 13,
        title: "A prophet warns against the altar at Bethel",
        verses: 34,
        run: ch13::run,
    },
    Chapter {
        book: "1 Kings",
        number: 14,
        title: "The houses of Jeroboam and Rehoboam pass to their sons",
        verses: 31,
        run: ch14::run,
    },
    Chapter {
        book: "1 Kings",
        number: 15,
        title: "Judah and Israel follow separate successors",
        verses: 34,
        run: ch15::run,
    },
    Chapter {
        book: "1 Kings",
        number: 16,
        title: "Tirzah yields to Samaria and Ahab reigns",
        verses: 34,
        run: ch16::run,
    },
    Chapter {
        book: "1 Kings",
        number: 17,
        title: "Elijah and the widow of Zarephath",
        verses: 24,
        run: ch17::run,
    },
    Chapter {
        book: "1 Kings",
        number: 18,
        title: "The altar at Carmel is restored and the rain returns",
        verses: 46,
        run: ch18::run,
    },
    Chapter {
        book: "1 Kings",
        number: 19,
        title: "Elijah calls Elisha",
        verses: 21,
        run: ch19::run,
    },
    Chapter {
        book: "1 Kings",
        number: 20,
        title: "Ahab makes a covenant with Ben Hadad",
        verses: 43,
        run: ch20::run,
    },
    Chapter {
        book: "1 Kings",
        number: 21,
        title: "Naboth's vineyard and Ahab's judgment",
        verses: 29,
        run: ch21::run,
    },
    Chapter {
        book: "1 Kings",
        number: 22,
        title: "Ahab falls and the two thrones pass on",
        verses: 53,
        run: ch22::run,
    },
];
