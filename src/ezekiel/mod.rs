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
mod ch23;
mod ch24;
mod ch25;
mod ch26;
mod ch27;
mod ch28;
mod ch29;
mod ch30;
mod ch31;
mod ch32;
mod ch33;
mod ch34;
mod ch35;
mod ch36;
mod ch37;
mod ch38;
mod ch39;
mod ch40;
mod ch41;
mod ch42;
mod ch43;
mod ch44;
mod ch45;
mod ch46;
mod ch47;
mod ch48;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Ezekiel",
        number: 1,
        title: "The vision by the Chebar",
        verses: 28,
        run: ch01::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 2,
        title: "The prophet is sent",
        verses: 10,
        run: ch02::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 3,
        title: "The scroll and the watchman's charge",
        verses: 27,
        run: ch03::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 4,
        title: "“You also, son of man, take a tile, and lay it…",
        verses: 17,
        run: ch04::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 5,
        title: "“You, son of man, take a sharp sword. You shall take…",
        verses: 17,
        run: ch05::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 6,
        title: "The LORD’s word came to me, saying",
        verses: 14,
        run: ch06::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 7,
        title: "Moreover the LORD’s word came to me, saying",
        verses: 27,
        run: ch07::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 8,
        title: "The vision of Jerusalem's sanctuary",
        verses: 18,
        run: ch08::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 9,
        title: "Then he cried in my ears with a loud voice, saying…",
        verses: 11,
        run: ch09::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 10,
        title: "Then I looked, and see, in the expanse that was over…",
        verses: 22,
        run: ch10::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 11,
        title: "The vision returns to the exiles",
        verses: 25,
        run: ch11::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 12,
        title: "The sign of the exile's baggage",
        verses: 28,
        run: ch12::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 13,
        title: "The LORD’s word came to me, saying",
        verses: 23,
        run: ch13::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 14,
        title: "Then some of the elders of Israel came to me and…",
        verses: 23,
        run: ch14::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 15,
        title: "The LORD’s word came to me, saying",
        verses: 8,
        run: ch15::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 16,
        title: "Again the LORD’s word came to me, saying",
        verses: 63,
        run: ch16::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 17,
        title: "The LORD’s word came to me, saying",
        verses: 24,
        run: ch17::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 18,
        title: "The LORD’s word came to me again, saying",
        verses: 32,
        run: ch18::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 19,
        title: "“Moreover, take up a lamentation for the princes of Israel",
        verses: 14,
        run: ch19::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 20,
        title: "In the seventh year, in the fifth month, the tenth day…",
        verses: 49,
        run: ch20::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 21,
        title: "The LORD’s word came to me, saying",
        verses: 32,
        run: ch21::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 22,
        title: "Moreover the LORD’s word came to me, saying",
        verses: 31,
        run: ch22::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 23,
        title: "The LORD’s word came again to me, saying",
        verses: 49,
        run: ch23::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 24,
        title: "The siege sign and the death of Ezekiel's wife",
        verses: 27,
        run: ch24::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 25,
        title: "The LORD’s word came to me, saying",
        verses: 17,
        run: ch25::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 26,
        title: "In the eleventh year, in the first of the month, the…",
        verses: 21,
        run: ch26::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 27,
        title: "The LORD’s word came again to me, saying",
        verses: 36,
        run: ch27::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 28,
        title: "The LORD’s word came again to me, saying",
        verses: 26,
        run: ch28::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 29,
        title: "In the tenth year, in the tenth month, on the twelfth…",
        verses: 21,
        run: ch29::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 30,
        title: "The LORD’s word came again to me, saying",
        verses: 26,
        run: ch30::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 31,
        title: "In the eleventh year, in the third month, in the first…",
        verses: 18,
        run: ch31::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 32,
        title: "In the twelfth year, in the twelfth month, in the first…",
        verses: 32,
        run: ch32::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 33,
        title: "The watchman and the report from Jerusalem",
        verses: 33,
        run: ch33::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 34,
        title: "The LORD’s word came to me, saying",
        verses: 31,
        run: ch34::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 35,
        title: "Moreover the LORD’s word came to me, saying",
        verses: 15,
        run: ch35::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 36,
        title: "You, son of man, prophesy to the mountains of Israel, and…",
        verses: 38,
        run: ch36::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 37,
        title: "The dry bones and the sign of the two sticks",
        verses: 28,
        run: ch37::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 38,
        title: "The LORD’s word came to me, saying",
        verses: 23,
        run: ch38::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 39,
        title: "“You, son of man, prophesy against Gog, and say, ‘The Lord…",
        verses: 29,
        run: ch39::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 40,
        title: "The temple vision begins",
        verses: 49,
        run: ch40::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 41,
        title: "He brought me to the nave and measured the posts, six…",
        verses: 26,
        run: ch41::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 42,
        title: "Then he brought me out into the outer court, the way…",
        verses: 20,
        run: ch42::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 43,
        title: "Afterward he brought me to the gate, even the gate that…",
        verses: 27,
        run: ch43::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 44,
        title: "Then he brought me back by the way of the outer…",
        verses: 31,
        run: ch44::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 45,
        title: "“‘“Moreover, when you divide by lot the land for inheritance, you…",
        verses: 25,
        run: ch45::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 46,
        title: "“‘The Lord GOD says: “The gate of the inner court that…",
        verses: 24,
        run: ch46::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 47,
        title: "The river and the boundaries of the vision",
        verses: 23,
        run: ch47::run,
    },
    Chapter {
        book: "Ezekiel",
        number: 48,
        title: "The allotments and the gates of the visionary city",
        verses: 35,
        run: ch48::run,
    },
];
