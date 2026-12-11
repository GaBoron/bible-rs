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
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "2 Kings",
        number: 1,
        title: "Ahaziah dies and Joram succeeds in Israel",
        verses: 18,
        run: ch01::run,
    },
    Chapter {
        book: "2 Kings",
        number: 2,
        title: "Elijah is taken and Elisha takes the mantle",
        verses: 25,
        run: ch02::run,
    },
    Chapter {
        book: "2 Kings",
        number: 3,
        title: "Israel and Judah go against Moab",
        verses: 27,
        run: ch03::run,
    },
    Chapter {
        book: "2 Kings",
        number: 4,
        title: "Oil, bread, and the Shunammite household",
        verses: 44,
        run: ch04::run,
    },
    Chapter {
        book: "2 Kings",
        number: 5,
        title: "Naaman is cleansed and Gehazi is exposed",
        verses: 27,
        run: ch05::run,
    },
    Chapter {
        book: "2 Kings",
        number: 6,
        title: "The siege of Samaria begins",
        verses: 33,
        run: ch06::run,
    },
    Chapter {
        book: "2 Kings",
        number: 7,
        title: "The siege lifts and grain returns to the market",
        verses: 20,
        run: ch07::run,
    },
    Chapter {
        book: "2 Kings",
        number: 8,
        title: "The Shunammite estate and successions in Aram and Judah",
        verses: 29,
        run: ch08::run,
    },
    Chapter {
        book: "2 Kings",
        number: 9,
        title: "Jehu rises and the house of Ahab falls",
        verses: 37,
        run: ch09::run,
    },
    Chapter {
        book: "2 Kings",
        number: 10,
        title: "Jehu's reign and successor",
        verses: 36,
        run: ch10::run,
    },
    Chapter {
        book: "2 Kings",
        number: 11,
        title: "Joash survives Athaliah and is made king",
        verses: 21,
        run: ch11::run,
    },
    Chapter {
        book: "2 Kings",
        number: 12,
        title: "The temple is repaired under Joash",
        verses: 21,
        run: ch12::run,
    },
    Chapter {
        book: "2 Kings",
        number: 13,
        title: "Kings of Israel and the death of Elisha",
        verses: 25,
        run: ch13::run,
    },
    Chapter {
        book: "2 Kings",
        number: 14,
        title: "Amaziah and the second Jeroboam",
        verses: 29,
        run: ch14::run,
    },
    Chapter {
        book: "2 Kings",
        number: 15,
        title: "The last succession cycles in Samaria",
        verses: 38,
        run: ch15::run,
    },
    Chapter {
        book: "2 Kings",
        number: 16,
        title: "Ahaz changes the arrangement of the temple",
        verses: 20,
        run: ch16::run,
    },
    Chapter {
        book: "2 Kings",
        number: 17,
        title: "Samaria falls and Israel goes into exile",
        verses: 41,
        run: ch17::run,
    },
    Chapter {
        book: "2 Kings",
        number: 18,
        title: "Hezekiah and the Assyrian threat",
        verses: 37,
        run: ch18::run,
    },
    Chapter {
        book: "2 Kings",
        number: 19,
        title: "Jerusalem is spared",
        verses: 37,
        run: ch19::run,
    },
    Chapter {
        book: "2 Kings",
        number: 20,
        title: "Hezekiah receives more years and hears of Babylon",
        verses: 21,
        run: ch20::run,
    },
    Chapter {
        book: "2 Kings",
        number: 21,
        title: "Manasseh and Amon are succeeded by Josiah",
        verses: 26,
        run: ch21::run,
    },
    Chapter {
        book: "2 Kings",
        number: 22,
        title: "Hilkiah finds the book of the law",
        verses: 20,
        run: ch22::run,
    },
    Chapter {
        book: "2 Kings",
        number: 23,
        title: "Josiah renews the covenant and Judah passes to new kings",
        verses: 37,
        run: ch23::run,
    },
    Chapter {
        book: "2 Kings",
        number: 24,
        title: "Babylon deports Jehoiachin and sets Zedekiah on the throne",
        verses: 20,
        run: ch24::run,
    },
    Chapter {
        book: "2 Kings",
        number: 25,
        title: "Jerusalem burns and Jehoiachin is released in exile",
        verses: 30,
        run: ch25::run,
    },
];
