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

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Proverbs",
        number: 1,
        title: "The purpose of the proverbs",
        verses: 33,
        run: ch01::run,
    },
    Chapter {
        book: "Proverbs",
        number: 2,
        title: "My son, if you will receive my words, and…",
        verses: 22,
        run: ch02::run,
    },
    Chapter {
        book: "Proverbs",
        number: 3,
        title: "My son, don’t forget my teaching, but let your…",
        verses: 35,
        run: ch03::run,
    },
    Chapter {
        book: "Proverbs",
        number: 4,
        title: "Listen, sons, to a father’s instruction. Pay attention and…",
        verses: 27,
        run: ch04::run,
    },
    Chapter {
        book: "Proverbs",
        number: 5,
        title: "My son, pay attention to my wisdom. Turn your…",
        verses: 23,
        run: ch05::run,
    },
    Chapter {
        book: "Proverbs",
        number: 6,
        title: "My son, if you have become collateral for your…",
        verses: 35,
        run: ch06::run,
    },
    Chapter {
        book: "Proverbs",
        number: 7,
        title: "My son, keep my words. Lay up my commandments…",
        verses: 27,
        run: ch07::run,
    },
    Chapter {
        book: "Proverbs",
        number: 8,
        title: "Wisdom calls in the open air",
        verses: 36,
        run: ch08::run,
    },
    Chapter {
        book: "Proverbs",
        number: 9,
        title: "Wisdom has built her house. She has carved out…",
        verses: 18,
        run: ch09::run,
    },
    Chapter {
        book: "Proverbs",
        number: 10,
        title: "The proverbs of Solomon",
        verses: 32,
        run: ch10::run,
    },
    Chapter {
        book: "Proverbs",
        number: 11,
        title: "A false balance is an abomination to the LORD…",
        verses: 31,
        run: ch11::run,
    },
    Chapter {
        book: "Proverbs",
        number: 12,
        title: "Whoever loves correction loves knowledge, but he who hates…",
        verses: 28,
        run: ch12::run,
    },
    Chapter {
        book: "Proverbs",
        number: 13,
        title: "A wise son listens to his father’s instruction, but…",
        verses: 25,
        run: ch13::run,
    },
    Chapter {
        book: "Proverbs",
        number: 14,
        title: "Every wise woman builds her house, but the foolish…",
        verses: 35,
        run: ch14::run,
    },
    Chapter {
        book: "Proverbs",
        number: 15,
        title: "A gentle answer turns away wrath, but a harsh…",
        verses: 33,
        run: ch15::run,
    },
    Chapter {
        book: "Proverbs",
        number: 16,
        title: "The plans of the heart belong to man, but…",
        verses: 33,
        run: ch16::run,
    },
    Chapter {
        book: "Proverbs",
        number: 17,
        title: "Better is a dry morsel with quietness, than a…",
        verses: 28,
        run: ch17::run,
    },
    Chapter {
        book: "Proverbs",
        number: 18,
        title: "A man who isolates himself pursues selfishness, and defies…",
        verses: 24,
        run: ch18::run,
    },
    Chapter {
        book: "Proverbs",
        number: 19,
        title: "Better is the poor who walks in his integrity…",
        verses: 29,
        run: ch19::run,
    },
    Chapter {
        book: "Proverbs",
        number: 20,
        title: "Wine is a mocker and beer is a brawler.…",
        verses: 30,
        run: ch20::run,
    },
    Chapter {
        book: "Proverbs",
        number: 21,
        title: "The king’s heart is in the LORD’s hand like…",
        verses: 31,
        run: ch21::run,
    },
    Chapter {
        book: "Proverbs",
        number: 22,
        title: "A good name is more desirable than great riches…",
        verses: 29,
        run: ch22::run,
    },
    Chapter {
        book: "Proverbs",
        number: 23,
        title: "When you sit to eat with a ruler, consider…",
        verses: 35,
        run: ch23::run,
    },
    Chapter {
        book: "Proverbs",
        number: 24,
        title: "Don’t be envious of evil men, neither desire to…",
        verses: 34,
        run: ch24::run,
    },
    Chapter {
        book: "Proverbs",
        number: 25,
        title: "The proverbs copied by Hezekiah's men",
        verses: 28,
        run: ch25::run,
    },
    Chapter {
        book: "Proverbs",
        number: 26,
        title: "Like snow in summer, and as rain in harvest…",
        verses: 28,
        run: ch26::run,
    },
    Chapter {
        book: "Proverbs",
        number: 27,
        title: "Don’t boast about tomorrow; for you don’t know what…",
        verses: 27,
        run: ch27::run,
    },
    Chapter {
        book: "Proverbs",
        number: 28,
        title: "The wicked flee when no one pursues; but the…",
        verses: 28,
        run: ch28::run,
    },
    Chapter {
        book: "Proverbs",
        number: 29,
        title: "He who is often rebuked and stiffens his neck…",
        verses: 27,
        run: ch29::run,
    },
    Chapter {
        book: "Proverbs",
        number: 30,
        title: "The words of Agur",
        verses: 33,
        run: ch30::run,
    },
    Chapter {
        book: "Proverbs",
        number: 31,
        title: "The words of King Lemuel",
        verses: 31,
        run: ch31::run,
    },
];
