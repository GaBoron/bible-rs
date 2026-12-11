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
mod ch25;
mod ch26;
mod ch27;
mod ch28;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Matthew",
        number: 1,
        title: "The genealogy and the birth of Jesus",
        verses: 25,
        run: ch01::run,
    },
    Chapter {
        book: "Matthew",
        number: 2,
        title: "Bethlehem, Egypt, and Nazareth",
        verses: 23,
        run: ch02::run,
    },
    Chapter {
        book: "Matthew",
        number: 3,
        title: "John and the baptism in the Jordan",
        verses: 17,
        run: ch03::run,
    },
    Chapter {
        book: "Matthew",
        number: 4,
        title: "Temptation and the first disciples",
        verses: 25,
        run: ch04::run,
    },
    Chapter {
        book: "Matthew",
        number: 5,
        title: "The sermon on the mountain",
        verses: 48,
        run: ch05::run,
    },
    Chapter {
        book: "Matthew",
        number: 6,
        title: "Prayer, trust, and treasure",
        verses: 34,
        run: ch06::run,
    },
    Chapter {
        book: "Matthew",
        number: 7,
        title: "The end of the sermon",
        verses: 29,
        run: ch07::run,
    },
    Chapter {
        book: "Matthew",
        number: 8,
        title: "When he came down from the mountain, great multitudes followed him.",
        verses: 34,
        run: ch08::run,
    },
    Chapter {
        book: "Matthew",
        number: 9,
        title: "He entered into a boat and crossed over, and came into…",
        verses: 38,
        run: ch09::run,
    },
    Chapter {
        book: "Matthew",
        number: 10,
        title: "The twelve are named and sent",
        verses: 42,
        run: ch10::run,
    },
    Chapter {
        book: "Matthew",
        number: 11,
        title: "When Jesus had finished directing his twelve disciples, he departed from…",
        verses: 30,
        run: ch11::run,
    },
    Chapter {
        book: "Matthew",
        number: 12,
        title: "At that time, Jesus went on the Sabbath day through the…",
        verses: 50,
        run: ch12::run,
    },
    Chapter {
        book: "Matthew",
        number: 13,
        title: "On that day Jesus went out of the house and sat…",
        verses: 58,
        run: ch13::run,
    },
    Chapter {
        book: "Matthew",
        number: 14,
        title: "The death of John and the feeding of the crowd",
        verses: 36,
        run: ch14::run,
    },
    Chapter {
        book: "Matthew",
        number: 15,
        title: "Then Pharisees and scribes came to Jesus from Jerusalem, saying",
        verses: 39,
        run: ch15::run,
    },
    Chapter {
        book: "Matthew",
        number: 16,
        title: "Peter's confession",
        verses: 28,
        run: ch16::run,
    },
    Chapter {
        book: "Matthew",
        number: 17,
        title: "The transfiguration",
        verses: 27,
        run: ch17::run,
    },
    Chapter {
        book: "Matthew",
        number: 18,
        title: "In that hour the disciples came to Jesus, saying, “Who then…",
        verses: 35,
        run: ch18::run,
    },
    Chapter {
        book: "Matthew",
        number: 19,
        title: "When Jesus had finished these words, he departed from Galilee and…",
        verses: 30,
        run: ch19::run,
    },
    Chapter {
        book: "Matthew",
        number: 20,
        title: "“For the Kingdom of Heaven is like a man who was…",
        verses: 34,
        run: ch20::run,
    },
    Chapter {
        book: "Matthew",
        number: 21,
        title: "The entry into Jerusalem",
        verses: 46,
        run: ch21::run,
    },
    Chapter {
        book: "Matthew",
        number: 22,
        title: "Jesus answered and spoke to them again in parables, saying",
        verses: 46,
        run: ch22::run,
    },
    Chapter {
        book: "Matthew",
        number: 23,
        title: "Then Jesus spoke to the multitudes and to his disciples",
        verses: 39,
        run: ch23::run,
    },
    Chapter {
        book: "Matthew",
        number: 24,
        title: "Jesus went out from the temple, and was going on his…",
        verses: 51,
        run: ch24::run,
    },
    Chapter {
        book: "Matthew",
        number: 25,
        title: "“Then the Kingdom of Heaven will be like ten virgins who…",
        verses: 46,
        run: ch25::run,
    },
    Chapter {
        book: "Matthew",
        number: 26,
        title: "The supper, arrest, and trial",
        verses: 75,
        run: ch26::run,
    },
    Chapter {
        book: "Matthew",
        number: 27,
        title: "The crucifixion and burial",
        verses: 66,
        run: ch27::run,
    },
    Chapter {
        book: "Matthew",
        number: 28,
        title: "The empty tomb and the commission",
        verses: 20,
        run: ch28::run,
    },
];
