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
mod ch17;
mod ch18;
mod ch19;
mod ch20;
mod ch21;
mod ch22;
mod ch23;
mod ch24;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Luke",
        number: 1,
        title: "The announcements and birth of John",
        verses: 80,
        run: ch01::run,
    },
    Chapter {
        book: "Luke",
        number: 2,
        title: "Jesus is born and presented in Jerusalem",
        verses: 52,
        run: ch02::run,
    },
    Chapter {
        book: "Luke",
        number: 3,
        title: "John and the genealogy",
        verses: 38,
        run: ch03::run,
    },
    Chapter {
        book: "Luke",
        number: 4,
        title: "Jesus, full of the Holy Spirit, returned from the Jordan and…",
        verses: 44,
        run: ch04::run,
    },
    Chapter {
        book: "Luke",
        number: 5,
        title: "Now while the multitude pressed on him and heard the word…",
        verses: 39,
        run: ch05::run,
    },
    Chapter {
        book: "Luke",
        number: 6,
        title: "Now on the second Sabbath after the first, he was going…",
        verses: 49,
        run: ch06::run,
    },
    Chapter {
        book: "Luke",
        number: 7,
        title: "After he had finished speaking in the hearing of the people…",
        verses: 50,
        run: ch07::run,
    },
    Chapter {
        book: "Luke",
        number: 8,
        title: "Soon afterwards, he went about through cities and villages, preaching and…",
        verses: 56,
        run: ch08::run,
    },
    Chapter {
        book: "Luke",
        number: 9,
        title: "He called the twelve together and gave them power and authority…",
        verses: 62,
        run: ch09::run,
    },
    Chapter {
        book: "Luke",
        number: 10,
        title: "The mission and the good Samaritan",
        verses: 42,
        run: ch10::run,
    },
    Chapter {
        book: "Luke",
        number: 11,
        title: "When he finished praying in a certain place, one of his…",
        verses: 54,
        run: ch11::run,
    },
    Chapter {
        book: "Luke",
        number: 12,
        title: "Meanwhile, when a multitude of many thousands had gathered together, so…",
        verses: 59,
        run: ch12::run,
    },
    Chapter {
        book: "Luke",
        number: 13,
        title: "Now there were some present at the same time who told…",
        verses: 35,
        run: ch13::run,
    },
    Chapter {
        book: "Luke",
        number: 14,
        title: "When he went into the house of one of the rulers…",
        verses: 35,
        run: ch14::run,
    },
    Chapter {
        book: "Luke",
        number: 15,
        title: "The lost sheep, coin, and son",
        verses: 32,
        run: ch15::run,
    },
    Chapter {
        book: "Luke",
        number: 16,
        title: "He also said to his disciples, “There was a certain rich…",
        verses: 31,
        run: ch16::run,
    },
    Chapter {
        book: "Luke",
        number: 17,
        title: "He said to the disciples, “It is impossible that no occasions…",
        verses: 37,
        run: ch17::run,
    },
    Chapter {
        book: "Luke",
        number: 18,
        title: "He also spoke a parable to them that they must always…",
        verses: 43,
        run: ch18::run,
    },
    Chapter {
        book: "Luke",
        number: 19,
        title: "The visit to Zacchaeus and the entry",
        verses: 48,
        run: ch19::run,
    },
    Chapter {
        book: "Luke",
        number: 20,
        title: "On one of those days, as he was teaching the people…",
        verses: 47,
        run: ch20::run,
    },
    Chapter {
        book: "Luke",
        number: 21,
        title: "He looked up and saw the rich people who were putting…",
        verses: 38,
        run: ch21::run,
    },
    Chapter {
        book: "Luke",
        number: 22,
        title: "Now the feast of unleavened bread, which is called the Passover…",
        verses: 71,
        run: ch22::run,
    },
    Chapter {
        book: "Luke",
        number: 23,
        title: "The trial, death, and burial",
        verses: 56,
        run: ch23::run,
    },
    Chapter {
        book: "Luke",
        number: 24,
        title: "The empty tomb, Emmaus, and the departure",
        verses: 53,
        run: ch24::run,
    },
];
