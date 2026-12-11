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
        book: "Acts",
        number: 1,
        title: "The ascension and the choice of Matthias",
        verses: 26,
        run: ch01::run,
    },
    Chapter {
        book: "Acts",
        number: 2,
        title: "Pentecost and the first assembly",
        verses: 47,
        run: ch02::run,
    },
    Chapter {
        book: "Acts",
        number: 3,
        title: "Peter and John were going up into the temple at the…",
        verses: 26,
        run: ch03::run,
    },
    Chapter {
        book: "Acts",
        number: 4,
        title: "Peter and John before the rulers",
        verses: 37,
        run: ch04::run,
    },
    Chapter {
        book: "Acts",
        number: 5,
        title: "Ananias and Sapphira and the apostles' hearing",
        verses: 42,
        run: ch05::run,
    },
    Chapter {
        book: "Acts",
        number: 6,
        title: "The seven are appointed",
        verses: 15,
        run: ch06::run,
    },
    Chapter {
        book: "Acts",
        number: 7,
        title: "Stephen's speech and death",
        verses: 60,
        run: ch07::run,
    },
    Chapter {
        book: "Acts",
        number: 8,
        title: "Philip and the Ethiopian traveler",
        verses: 40,
        run: ch08::run,
    },
    Chapter {
        book: "Acts",
        number: 9,
        title: "Saul on the way to Damascus",
        verses: 43,
        run: ch09::run,
    },
    Chapter {
        book: "Acts",
        number: 10,
        title: "Peter and the household of Cornelius",
        verses: 48,
        run: ch10::run,
    },
    Chapter {
        book: "Acts",
        number: 11,
        title: "The community in Antioch",
        verses: 30,
        run: ch11::run,
    },
    Chapter {
        book: "Acts",
        number: 12,
        title: "James dies and Peter leaves prison",
        verses: 25,
        run: ch12::run,
    },
    Chapter {
        book: "Acts",
        number: 13,
        title: "Barnabas and Saul are sent",
        verses: 52,
        run: ch13::run,
    },
    Chapter {
        book: "Acts",
        number: 14,
        title: "In Iconium, they entered together into the synagogue of the Jews…",
        verses: 28,
        run: ch14::run,
    },
    Chapter {
        book: "Acts",
        number: 15,
        title: "The council and its letter",
        verses: 41,
        run: ch15::run,
    },
    Chapter {
        book: "Acts",
        number: 16,
        title: "Lydia and the Philippian jailer",
        verses: 40,
        run: ch16::run,
    },
    Chapter {
        book: "Acts",
        number: 17,
        title: "Thessalonica, Berea, and Athens",
        verses: 34,
        run: ch17::run,
    },
    Chapter {
        book: "Acts",
        number: 18,
        title: "Corinth and the household of Aquila",
        verses: 28,
        run: ch18::run,
    },
    Chapter {
        book: "Acts",
        number: 19,
        title: "Paul at Ephesus",
        verses: 41,
        run: ch19::run,
    },
    Chapter {
        book: "Acts",
        number: 20,
        title: "The farewell at Miletus",
        verses: 38,
        run: ch20::run,
    },
    Chapter {
        book: "Acts",
        number: 21,
        title: "Paul comes to Jerusalem and is taken into custody",
        verses: 40,
        run: ch21::run,
    },
    Chapter {
        book: "Acts",
        number: 22,
        title: "Paul's defense",
        verses: 30,
        run: ch22::run,
    },
    Chapter {
        book: "Acts",
        number: 23,
        title: "Paul is brought to Caesarea",
        verses: 35,
        run: ch23::run,
    },
    Chapter {
        book: "Acts",
        number: 24,
        title: "The hearing before Felix",
        verses: 27,
        run: ch24::run,
    },
    Chapter {
        book: "Acts",
        number: 25,
        title: "Paul appeals to Caesar",
        verses: 27,
        run: ch25::run,
    },
    Chapter {
        book: "Acts",
        number: 26,
        title: "Paul before Agrippa",
        verses: 32,
        run: ch26::run,
    },
    Chapter {
        book: "Acts",
        number: 27,
        title: "The voyage and wreck",
        verses: 44,
        run: ch27::run,
    },
    Chapter {
        book: "Acts",
        number: 28,
        title: "Malta and the years in Rome",
        verses: 31,
        run: ch28::run,
    },
];
