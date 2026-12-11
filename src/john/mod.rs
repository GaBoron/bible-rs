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
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "John",
        number: 1,
        title: "The Word and John's testimony",
        verses: 51,
        run: ch01::run,
    },
    Chapter {
        book: "John",
        number: 2,
        title: "The sign at Cana",
        verses: 25,
        run: ch02::run,
    },
    Chapter {
        book: "John",
        number: 3,
        title: "Jesus and Nicodemus",
        verses: 36,
        run: ch03::run,
    },
    Chapter {
        book: "John",
        number: 4,
        title: "The woman of Samaria",
        verses: 54,
        run: ch04::run,
    },
    Chapter {
        book: "John",
        number: 5,
        title: "After these things, there was a feast of the Jews, and…",
        verses: 47,
        run: ch05::run,
    },
    Chapter {
        book: "John",
        number: 6,
        title: "After these things, Jesus went away to the other side of…",
        verses: 71,
        run: ch06::run,
    },
    Chapter {
        book: "John",
        number: 7,
        title: "After these things, Jesus was walking in Galilee, for he wouldn’t…",
        verses: 53,
        run: ch07::run,
    },
    Chapter {
        book: "John",
        number: 8,
        title: "but Jesus went to the Mount of Olives.",
        verses: 59,
        run: ch08::run,
    },
    Chapter {
        book: "John",
        number: 9,
        title: "The man born blind",
        verses: 41,
        run: ch09::run,
    },
    Chapter {
        book: "John",
        number: 10,
        title: "“Most certainly, I tell you, one who doesn’t enter by the…",
        verses: 42,
        run: ch10::run,
    },
    Chapter {
        book: "John",
        number: 11,
        title: "Lazarus is called out of the tomb",
        verses: 57,
        run: ch11::run,
    },
    Chapter {
        book: "John",
        number: 12,
        title: "Then, six days before the Passover, Jesus came to Bethany, where…",
        verses: 50,
        run: ch12::run,
    },
    Chapter {
        book: "John",
        number: 13,
        title: "The meal and the washing of feet",
        verses: 38,
        run: ch13::run,
    },
    Chapter {
        book: "John",
        number: 14,
        title: "“Don’t let your heart be troubled. Believe in God. Believe also…",
        verses: 31,
        run: ch14::run,
    },
    Chapter {
        book: "John",
        number: 15,
        title: "“I am the true vine, and my Father is the farmer.",
        verses: 27,
        run: ch15::run,
    },
    Chapter {
        book: "John",
        number: 16,
        title: "“I have said these things to you so that you wouldn’t…",
        verses: 33,
        run: ch16::run,
    },
    Chapter {
        book: "John",
        number: 17,
        title: "Jesus said these things, then lifting up his eyes to heaven…",
        verses: 26,
        run: ch17::run,
    },
    Chapter {
        book: "John",
        number: 18,
        title: "The arrest and Peter's denials",
        verses: 40,
        run: ch18::run,
    },
    Chapter {
        book: "John",
        number: 19,
        title: "The death and burial of Jesus",
        verses: 42,
        run: ch19::run,
    },
    Chapter {
        book: "John",
        number: 20,
        title: "Mary Magdalene and Thomas",
        verses: 31,
        run: ch20::run,
    },
    Chapter {
        book: "John",
        number: 21,
        title: "The catch of fish and the charge to Peter",
        verses: 25,
        run: ch21::run,
    },
];
