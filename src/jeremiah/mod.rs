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
mod ch49;
mod ch50;
mod ch51;
mod ch52;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Jeremiah",
        number: 1,
        title: "Jeremiah is called",
        verses: 19,
        run: ch01::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 2,
        title: "The LORD’s word came to me, saying",
        verses: 37,
        run: ch02::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 3,
        title: "“They say, ‘If a man puts away his wife, and she…",
        verses: 25,
        run: ch03::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 4,
        title: "“If you will return, Israel,” says the LORD, “if you will…",
        verses: 31,
        run: ch04::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 5,
        title: "“Run back and forth through the streets of Jerusalem, and see…",
        verses: 31,
        run: ch05::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 6,
        title: "“Flee for safety, you children of Benjamin, out of the middle…",
        verses: 30,
        run: ch06::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 7,
        title: "The word at the gate of the temple",
        verses: 34,
        run: ch07::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 8,
        title: "“At that time,” says the LORD, “they will bring the bones…",
        verses: 22,
        run: ch08::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 9,
        title: "Oh that my head were waters, and my eyes a spring…",
        verses: 26,
        run: ch09::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 10,
        title: "Hear the word which the LORD speaks to you, house of…",
        verses: 25,
        run: ch10::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 11,
        title: "The word that came to Jeremiah from the LORD, saying",
        verses: 23,
        run: ch11::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 12,
        title: "You are righteous, LORD, when I contend with you; yet I…",
        verses: 17,
        run: ch12::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 13,
        title: "The linen belt as a sign",
        verses: 27,
        run: ch13::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 14,
        title: "This is the LORD’s word that came to Jeremiah concerning the…",
        verses: 22,
        run: ch14::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 15,
        title: "Then the LORD said to me, “Though Moses and Samuel stood…",
        verses: 21,
        run: ch15::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 16,
        title: "Then the LORD’s word came to me, saying",
        verses: 21,
        run: ch16::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 17,
        title: "“The sin of Judah is written with a pen of iron…",
        verses: 27,
        run: ch17::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 18,
        title: "The word which came to Jeremiah from the LORD, saying",
        verses: 23,
        run: ch18::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 19,
        title: "Thus said the LORD, “Go, and buy a potter’s earthen container…",
        verses: 15,
        run: ch19::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 20,
        title: "Pashhur restrains Jeremiah and the prophet replies",
        verses: 18,
        run: ch20::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 21,
        title: "The word which came to Jeremiah from the LORD, when King…",
        verses: 14,
        run: ch21::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 22,
        title: "The LORD said, “Go down to the house of the king…",
        verses: 30,
        run: ch22::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 23,
        title: "“Woe to the shepherds who destroy and scatter the sheep of…",
        verses: 40,
        run: ch23::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 24,
        title: "The LORD showed me, and behold, two baskets of figs were…",
        verses: 10,
        run: ch24::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 25,
        title: "The word that came to Jeremiah concerning all the people of…",
        verses: 38,
        run: ch25::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 26,
        title: "Jeremiah's trial",
        verses: 24,
        run: ch26::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 27,
        title: "In the beginning of the reign of Jehoiakim the son of…",
        verses: 22,
        run: ch27::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 28,
        title: "Hananiah breaks the yoke",
        verses: 17,
        run: ch28::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 29,
        title: "The letter to those in exile",
        verses: 32,
        run: ch29::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 30,
        title: "The word that came to Jeremiah from the LORD, saying",
        verses: 24,
        run: ch30::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 31,
        title: "The promise of a new covenant",
        verses: 40,
        run: ch31::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 32,
        title: "The field at Anathoth and the deeds",
        verses: 44,
        run: ch32::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 33,
        title: "Moreover the LORD’s word came to Jeremiah the second time, while…",
        verses: 26,
        run: ch33::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 34,
        title: "The word which came to Jeremiah from the LORD, when Nebuchadnezzar…",
        verses: 22,
        run: ch34::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 35,
        title: "The word which came to Jeremiah from the LORD in the…",
        verses: 19,
        run: ch35::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 36,
        title: "Baruch writes, the king burns, and the scroll is rewritten",
        verses: 32,
        run: ch36::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 37,
        title: "Jeremiah is imprisoned",
        verses: 21,
        run: ch37::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 38,
        title: "Jeremiah is lifted out of the cistern",
        verses: 28,
        run: ch38::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 39,
        title: "The fall and Jeremiah's release",
        verses: 18,
        run: ch39::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 40,
        title: "Jeremiah stays with Gedaliah",
        verses: 16,
        run: ch40::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 41,
        title: "Now in the seventh month, Ishmael the son of Nethaniah, the…",
        verses: 18,
        run: ch41::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 42,
        title: "Then all the captains of the forces, and Johanan the son…",
        verses: 22,
        run: ch42::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 43,
        title: "The party goes to Egypt",
        verses: 13,
        run: ch43::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 44,
        title: "The word that came to Jeremiah concerning all the Jews who…",
        verses: 30,
        run: ch44::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 45,
        title: "The word to Baruch",
        verses: 5,
        run: ch45::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 46,
        title: "The LORD’s word which came to Jeremiah the prophet concerning the…",
        verses: 28,
        run: ch46::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 47,
        title: "The LORD’s word that came to Jeremiah the prophet concerning the…",
        verses: 7,
        run: ch47::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 48,
        title: "Of Moab. The LORD of Armies, the God of Israel, says…",
        verses: 47,
        run: ch48::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 49,
        title: "Of the children of Ammon. The LORD says: “Has Israel no…",
        verses: 39,
        run: ch49::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 50,
        title: "The word that the LORD spoke concerning Babylon, concerning the land…",
        verses: 46,
        run: ch50::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 51,
        title: "The LORD says: “Behold, I will raise up against Babylon, and…",
        verses: 64,
        run: ch51::run,
    },
    Chapter {
        book: "Jeremiah",
        number: 52,
        title: "The fall and the release of Jehoiachin are recounted",
        verses: 34,
        run: ch52::run,
    },
];
