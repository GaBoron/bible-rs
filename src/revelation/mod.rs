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
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Revelation",
        number: 1,
        title: "Patmos and the seven assemblies",
        verses: 20,
        run: ch01::run,
    },
    Chapter {
        book: "Revelation",
        number: 2,
        title: "Messages to Ephesus, Smyrna, Pergamum, and Thyatira",
        verses: 29,
        run: ch02::run,
    },
    Chapter {
        book: "Revelation",
        number: 3,
        title: "Messages to Sardis, Philadelphia, and Laodicea",
        verses: 22,
        run: ch03::run,
    },
    Chapter {
        book: "Revelation",
        number: 4,
        title: "The throne vision",
        verses: 11,
        run: ch04::run,
    },
    Chapter {
        book: "Revelation",
        number: 5,
        title: "The scroll and the Lamb",
        verses: 14,
        run: ch05::run,
    },
    Chapter {
        book: "Revelation",
        number: 6,
        title: "The seals begin to open",
        verses: 17,
        run: ch06::run,
    },
    Chapter {
        book: "Revelation",
        number: 7,
        title: "The seal and the multitude",
        verses: 17,
        run: ch07::run,
    },
    Chapter {
        book: "Revelation",
        number: 8,
        title: "The seventh seal and the trumpets",
        verses: 13,
        run: ch08::run,
    },
    Chapter {
        book: "Revelation",
        number: 9,
        title: "The fifth and sixth trumpets",
        verses: 21,
        run: ch09::run,
    },
    Chapter {
        book: "Revelation",
        number: 10,
        title: "The little scroll",
        verses: 11,
        run: ch10::run,
    },
    Chapter {
        book: "Revelation",
        number: 11,
        title: "The two witnesses and the seventh trumpet",
        verses: 19,
        run: ch11::run,
    },
    Chapter {
        book: "Revelation",
        number: 12,
        title: "The woman and the dragon",
        verses: 17,
        run: ch12::run,
    },
    Chapter {
        book: "Revelation",
        number: 13,
        title: "The beasts",
        verses: 18,
        run: ch13::run,
    },
    Chapter {
        book: "Revelation",
        number: 14,
        title: "The Lamb, the harvest, and the messages",
        verses: 20,
        run: ch14::run,
    },
    Chapter {
        book: "Revelation",
        number: 15,
        title: "The seven bowls prepared",
        verses: 8,
        run: ch15::run,
    },
    Chapter {
        book: "Revelation",
        number: 16,
        title: "The bowls poured out in the vision",
        verses: 21,
        run: ch16::run,
    },
    Chapter {
        book: "Revelation",
        number: 17,
        title: "The vision of Babylon",
        verses: 18,
        run: ch17::run,
    },
    Chapter {
        book: "Revelation",
        number: 18,
        title: "The lament over Babylon",
        verses: 24,
        run: ch18::run,
    },
    Chapter {
        book: "Revelation",
        number: 19,
        title: "Rejoicing and the rider",
        verses: 21,
        run: ch19::run,
    },
    Chapter {
        book: "Revelation",
        number: 20,
        title: "The judgment in the vision",
        verses: 15,
        run: ch20::run,
    },
    Chapter {
        book: "Revelation",
        number: 21,
        title: "The new heaven and the holy city",
        verses: 27,
        run: ch21::run,
    },
    Chapter {
        book: "Revelation",
        number: 22,
        title: "The river, the tree, and the final invitation",
        verses: 21,
        run: ch22::run,
    },
];
