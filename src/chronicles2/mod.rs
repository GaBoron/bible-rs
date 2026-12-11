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
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "2 Chronicles",
        number: 1,
        title: "Solomon at Gibeon and the request for wisdom",
        verses: 17,
        run: ch01::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 2,
        title: "Solomon sends to Huram for the house",
        verses: 18,
        run: ch02::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 3,
        title: "The Chronicler identifies Mount Moriah",
        verses: 17,
        run: ch03::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 4,
        title: "The furnishings of the first Temple",
        verses: 22,
        run: ch04::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 5,
        title: "The Ark comes into the sanctuary",
        verses: 14,
        run: ch05::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 6,
        title: "Solomon prays before the assembly",
        verses: 42,
        run: ch06::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 7,
        title: "The fire and the dedication",
        verses: 22,
        run: ch07::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 8,
        title: "Solomon's cities and worship",
        verses: 18,
        run: ch08::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 9,
        title: "Sheba's visit and Solomon's death",
        verses: 31,
        run: ch09::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 10,
        title: "Rehoboam answers the people and the kingdom divides",
        verses: 19,
        run: ch10::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 11,
        title: "Rehoboam fortifies Judah and the Levites arrive",
        verses: 23,
        run: ch11::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 12,
        title: "Shishak comes against Jerusalem",
        verses: 16,
        run: ch12::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 13,
        title: "Abijah and the battle with Jeroboam",
        verses: 22,
        run: ch13::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 14,
        title: "Asa's reforms and the battle with Zerah",
        verses: 15,
        run: ch14::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 15,
        title: "Asa renews the covenant",
        verses: 19,
        run: ch15::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 16,
        title: "Asa turns to Aram and dies",
        verses: 14,
        run: ch16::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 17,
        title: "Jehoshaphat sends teachers through Judah",
        verses: 19,
        run: ch17::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 18,
        title: "Jehoshaphat and Ahab hear Micaiah",
        verses: 34,
        run: ch18::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 19,
        title: "Jehoshaphat sets judges in Judah",
        verses: 11,
        run: ch19::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 20,
        title: "Judah gathers in the valley of blessing",
        verses: 37,
        run: ch20::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 21,
        title: "The reign and death of Jehoram",
        verses: 20,
        run: ch21::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 22,
        title: "Ahaziah and Athaliah; Joash is hidden",
        verses: 12,
        run: ch22::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 23,
        title: "Jehoiada restores the line of David",
        verses: 21,
        run: ch23::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 24,
        title: "Joash repairs the Temple and later turns away",
        verses: 27,
        run: ch24::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 25,
        title: "Amaziah and Israel's Joash",
        verses: 28,
        run: ch25::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 26,
        title: "Uzziah's reign and his exclusion",
        verses: 23,
        run: ch26::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 27,
        title: "Jotham and the upper gate",
        verses: 9,
        run: ch27::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 28,
        title: "Ahaz and the captives returned to Judah",
        verses: 27,
        run: ch28::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 29,
        title: "Hezekiah opens the Temple doors",
        verses: 36,
        run: ch29::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 30,
        title: "The Passover in the second month",
        verses: 27,
        run: ch30::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 31,
        title: "The contributions and storehouses",
        verses: 21,
        run: ch31::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 32,
        title: "Sennacherib's threat and Hezekiah's last years",
        verses: 33,
        run: ch32::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 33,
        title: "Manasseh humbles himself and Amon succeeds",
        verses: 25,
        run: ch33::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 34,
        title: "Hilkiah's discovery and Josiah's covenant",
        verses: 33,
        run: ch34::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 35,
        title: "Josiah's Passover and death",
        verses: 27,
        run: ch35::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 36,
        title: "Exile and the proclamation of Cyrus",
        verses: 23,
        run: ch36::run,
    },
];
