use crate::Chapter;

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
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Mark",
        number: 1,
        title: "John, the baptism, and the first disciples",
        verses: 45,
        run: ch01::run,
    },
    Chapter {
        book: "Mark",
        number: 2,
        title: "When he entered again into Capernaum after some days, it was…",
        verses: 28,
        run: ch02::run,
    },
    Chapter {
        book: "Mark",
        number: 3,
        title: "He entered again into the synagogue, and there was a man…",
        verses: 35,
        run: ch03::run,
    },
    Chapter {
        book: "Mark",
        number: 4,
        title: "Again he began to teach by the seaside. A great multitude…",
        verses: 41,
        run: ch04::run,
    },
    Chapter {
        book: "Mark",
        number: 5,
        title: "They came to the other side of the sea, into the…",
        verses: 43,
        run: ch05::run,
    },
    Chapter {
        book: "Mark",
        number: 6,
        title: "John's death and the feeding of the five thousand",
        verses: 56,
        run: ch06::run,
    },
    Chapter {
        book: "Mark",
        number: 7,
        title: "Then the Pharisees and some of the scribes gathered together to…",
        verses: 37,
        run: ch07::run,
    },
    Chapter {
        book: "Mark",
        number: 8,
        title: "The feeding of the four thousand and Peter's confession",
        verses: 38,
        run: ch08::run,
    },
    Chapter {
        book: "Mark",
        number: 9,
        title: "The transfiguration and the disciples' dispute",
        verses: 50,
        run: ch09::run,
    },
    Chapter {
        book: "Mark",
        number: 10,
        title: "He arose from there and came into the borders of Judea…",
        verses: 52,
        run: ch10::run,
    },
    Chapter {
        book: "Mark",
        number: 11,
        title: "When they came near to Jerusalem, to Bethsphage and Bethany, at…",
        verses: 33,
        run: ch11::run,
    },
    Chapter {
        book: "Mark",
        number: 12,
        title: "He began to speak to them in parables. “A man planted…",
        verses: 44,
        run: ch12::run,
    },
    Chapter {
        book: "Mark",
        number: 13,
        title: "As he went out of the temple, one of his disciples…",
        verses: 37,
        run: ch13::run,
    },
    Chapter {
        book: "Mark",
        number: 14,
        title: "The supper and the arrest",
        verses: 72,
        run: ch14::run,
    },
    Chapter {
        book: "Mark",
        number: 15,
        title: "The death and burial of Jesus",
        verses: 47,
        run: ch15::run,
    },
    Chapter {
        book: "Mark",
        number: 16,
        title: "The women at the tomb and the concluding appearances",
        verses: 20,
        run: ch16::run,
    },
];
