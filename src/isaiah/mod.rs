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
mod ch53;
mod ch54;
mod ch55;
mod ch56;
mod ch57;
mod ch58;
mod ch59;
mod ch60;
mod ch61;
mod ch62;
mod ch63;
mod ch64;
mod ch65;
mod ch66;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Isaiah",
        number: 1,
        title: "The vision concerning Judah and Jerusalem",
        verses: 31,
        run: ch01::run,
    },
    Chapter {
        book: "Isaiah",
        number: 2,
        title: "This is what Isaiah the son of Amoz saw concerning Judah…",
        verses: 22,
        run: ch02::run,
    },
    Chapter {
        book: "Isaiah",
        number: 3,
        title: "For, behold, the Lord, GOD of Armies, takes away from Jerusalem…",
        verses: 26,
        run: ch03::run,
    },
    Chapter {
        book: "Isaiah",
        number: 4,
        title: "Seven women shall take hold of one man in that day…",
        verses: 6,
        run: ch04::run,
    },
    Chapter {
        book: "Isaiah",
        number: 5,
        title: "Let me sing for my well beloved a song of my…",
        verses: 30,
        run: ch05::run,
    },
    Chapter {
        book: "Isaiah",
        number: 6,
        title: "The throne vision and Isaiah's commission",
        verses: 13,
        run: ch06::run,
    },
    Chapter {
        book: "Isaiah",
        number: 7,
        title: "Ahaz and the sign",
        verses: 25,
        run: ch07::run,
    },
    Chapter {
        book: "Isaiah",
        number: 8,
        title: "The sign of Maher Shalal Hash Baz",
        verses: 22,
        run: ch08::run,
    },
    Chapter {
        book: "Isaiah",
        number: 9,
        title: "But there shall be no more gloom for her who was…",
        verses: 21,
        run: ch09::run,
    },
    Chapter {
        book: "Isaiah",
        number: 10,
        title: "Woe to those who decree unrighteous decrees, and to the writers…",
        verses: 34,
        run: ch10::run,
    },
    Chapter {
        book: "Isaiah",
        number: 11,
        title: "A shoot will come out of the stock of Jesse, and…",
        verses: 16,
        run: ch11::run,
    },
    Chapter {
        book: "Isaiah",
        number: 12,
        title: "In that day you will say, “I will give thanks to…",
        verses: 6,
        run: ch12::run,
    },
    Chapter {
        book: "Isaiah",
        number: 13,
        title: "The burden of Babylon, which Isaiah the son of Amoz saw.",
        verses: 22,
        run: ch13::run,
    },
    Chapter {
        book: "Isaiah",
        number: 14,
        title: "For the LORD will have compassion on Jacob, and will yet…",
        verses: 32,
        run: ch14::run,
    },
    Chapter {
        book: "Isaiah",
        number: 15,
        title: "The burden of Moab. For in a night, Ar of Moab…",
        verses: 9,
        run: ch15::run,
    },
    Chapter {
        book: "Isaiah",
        number: 16,
        title: "Send the lambs for the ruler of the land from Selah…",
        verses: 14,
        run: ch16::run,
    },
    Chapter {
        book: "Isaiah",
        number: 17,
        title: "The burden of Damascus. “Behold, Damascus is taken away from being…",
        verses: 14,
        run: ch17::run,
    },
    Chapter {
        book: "Isaiah",
        number: 18,
        title: "Ah, the land of the rustling of wings, which is beyond…",
        verses: 7,
        run: ch18::run,
    },
    Chapter {
        book: "Isaiah",
        number: 19,
        title: "The burden of Egypt. “Behold, the LORD rides on a swift…",
        verses: 25,
        run: ch19::run,
    },
    Chapter {
        book: "Isaiah",
        number: 20,
        title: "Isaiah's sign concerning Egypt and Cush",
        verses: 6,
        run: ch20::run,
    },
    Chapter {
        book: "Isaiah",
        number: 21,
        title: "The burden of the wilderness of the sea. As whirlwinds in…",
        verses: 17,
        run: ch21::run,
    },
    Chapter {
        book: "Isaiah",
        number: 22,
        title: "The burden of the valley of vision. What ails you now…",
        verses: 25,
        run: ch22::run,
    },
    Chapter {
        book: "Isaiah",
        number: 23,
        title: "The burden of Tyre. Howl, you ships of Tarshish! For it…",
        verses: 18,
        run: ch23::run,
    },
    Chapter {
        book: "Isaiah",
        number: 24,
        title: "Behold, the LORD makes the earth empty, makes it waste, turns…",
        verses: 23,
        run: ch24::run,
    },
    Chapter {
        book: "Isaiah",
        number: 25,
        title: "The LORD, you are my God. I will exalt you! I…",
        verses: 12,
        run: ch25::run,
    },
    Chapter {
        book: "Isaiah",
        number: 26,
        title: "In that day, this song will be sung in the land…",
        verses: 21,
        run: ch26::run,
    },
    Chapter {
        book: "Isaiah",
        number: 27,
        title: "In that day, the LORD with his hard and great and…",
        verses: 13,
        run: ch27::run,
    },
    Chapter {
        book: "Isaiah",
        number: 28,
        title: "Woe to the crown of pride of the drunkards of Ephraim…",
        verses: 29,
        run: ch28::run,
    },
    Chapter {
        book: "Isaiah",
        number: 29,
        title: "Woe to Ariel! Ariel, the city where David encamped! Add year…",
        verses: 24,
        run: ch29::run,
    },
    Chapter {
        book: "Isaiah",
        number: 30,
        title: "“Woe to the rebellious children”, says the LORD, “who take counsel…",
        verses: 33,
        run: ch30::run,
    },
    Chapter {
        book: "Isaiah",
        number: 31,
        title: "Woe to those who go down to Egypt for help, and…",
        verses: 9,
        run: ch31::run,
    },
    Chapter {
        book: "Isaiah",
        number: 32,
        title: "Behold, a king shall reign in righteousness, and princes shall rule…",
        verses: 20,
        run: ch32::run,
    },
    Chapter {
        book: "Isaiah",
        number: 33,
        title: "Woe to you who destroy, but you weren’t destroyed, and who…",
        verses: 24,
        run: ch33::run,
    },
    Chapter {
        book: "Isaiah",
        number: 34,
        title: "Come near, you nations, to hear! Listen, you peoples. Let the…",
        verses: 17,
        run: ch34::run,
    },
    Chapter {
        book: "Isaiah",
        number: 35,
        title: "The wilderness and the dry land will be glad. The desert…",
        verses: 10,
        run: ch35::run,
    },
    Chapter {
        book: "Isaiah",
        number: 36,
        title: "The Assyrian demand to Jerusalem",
        verses: 22,
        run: ch36::run,
    },
    Chapter {
        book: "Isaiah",
        number: 37,
        title: "Hezekiah prays and Assyria departs",
        verses: 38,
        run: ch37::run,
    },
    Chapter {
        book: "Isaiah",
        number: 38,
        title: "Hezekiah's sickness and renewed years",
        verses: 22,
        run: ch38::run,
    },
    Chapter {
        book: "Isaiah",
        number: 39,
        title: "The Babylonian envoys and the warning",
        verses: 8,
        run: ch39::run,
    },
    Chapter {
        book: "Isaiah",
        number: 40,
        title: "Comfort and the voice in the wilderness",
        verses: 31,
        run: ch40::run,
    },
    Chapter {
        book: "Isaiah",
        number: 41,
        title: "“Keep silent before me, islands, and let the peoples renew their…",
        verses: 29,
        run: ch41::run,
    },
    Chapter {
        book: "Isaiah",
        number: 42,
        title: "“Behold, my servant, whom I uphold, my chosen, in whom my…",
        verses: 25,
        run: ch42::run,
    },
    Chapter {
        book: "Isaiah",
        number: 43,
        title: "But now the LORD who created you, Jacob, and he who…",
        verses: 28,
        run: ch43::run,
    },
    Chapter {
        book: "Isaiah",
        number: 44,
        title: "Yet listen now, Jacob my servant, and Israel, whom I have…",
        verses: 28,
        run: ch44::run,
    },
    Chapter {
        book: "Isaiah",
        number: 45,
        title: "The LORD says to his anointed, to Cyrus, whose right hand…",
        verses: 25,
        run: ch45::run,
    },
    Chapter {
        book: "Isaiah",
        number: 46,
        title: "Bel bows down. Nebo stoops. Their idols are carried by animals…",
        verses: 13,
        run: ch46::run,
    },
    Chapter {
        book: "Isaiah",
        number: 47,
        title: "“Come down and sit in the dust, virgin daughter of Babylon.…",
        verses: 15,
        run: ch47::run,
    },
    Chapter {
        book: "Isaiah",
        number: 48,
        title: "“Hear this, house of Jacob, you who are called by the…",
        verses: 22,
        run: ch48::run,
    },
    Chapter {
        book: "Isaiah",
        number: 49,
        title: "Listen, islands, to me. Listen, you peoples, from afar: the LORD…",
        verses: 26,
        run: ch49::run,
    },
    Chapter {
        book: "Isaiah",
        number: 50,
        title: "The LORD says, “Where is the bill of your mother’s divorce…",
        verses: 11,
        run: ch50::run,
    },
    Chapter {
        book: "Isaiah",
        number: 51,
        title: "“Listen to me, you who follow after righteousness, you who seek…",
        verses: 23,
        run: ch51::run,
    },
    Chapter {
        book: "Isaiah",
        number: 52,
        title: "Awake, awake! Put on your strength, Zion. Put on your beautiful…",
        verses: 15,
        run: ch52::run,
    },
    Chapter {
        book: "Isaiah",
        number: 53,
        title: "The suffering servant",
        verses: 12,
        run: ch53::run,
    },
    Chapter {
        book: "Isaiah",
        number: 54,
        title: "“Sing, barren, you who didn’t give birth! Break out into singing…",
        verses: 17,
        run: ch54::run,
    },
    Chapter {
        book: "Isaiah",
        number: 55,
        title: "“Hey! Come, everyone who thirsts, to the waters! Come, he who…",
        verses: 13,
        run: ch55::run,
    },
    Chapter {
        book: "Isaiah",
        number: 56,
        title: "The LORD says: “Maintain justice and do what is right, for…",
        verses: 12,
        run: ch56::run,
    },
    Chapter {
        book: "Isaiah",
        number: 57,
        title: "The righteous perish, and no one lays it to heart. Merciful…",
        verses: 21,
        run: ch57::run,
    },
    Chapter {
        book: "Isaiah",
        number: 58,
        title: "“Cry aloud! Don’t spare! Lift up your voice like a trumpet!…",
        verses: 14,
        run: ch58::run,
    },
    Chapter {
        book: "Isaiah",
        number: 59,
        title: "Behold, the LORD’s hand is not shortened, that it can’t save…",
        verses: 21,
        run: ch59::run,
    },
    Chapter {
        book: "Isaiah",
        number: 60,
        title: "“Arise, shine; for your light has come, and the LORD’s glory…",
        verses: 22,
        run: ch60::run,
    },
    Chapter {
        book: "Isaiah",
        number: 61,
        title: "The Lord GOD’s Spirit is on me, because the LORD has…",
        verses: 11,
        run: ch61::run,
    },
    Chapter {
        book: "Isaiah",
        number: 62,
        title: "For Zion’s sake I will not hold my peace, and for…",
        verses: 12,
        run: ch62::run,
    },
    Chapter {
        book: "Isaiah",
        number: 63,
        title: "Who is this who comes from Edom, with dyed garments from…",
        verses: 19,
        run: ch63::run,
    },
    Chapter {
        book: "Isaiah",
        number: 64,
        title: "Oh that you would tear the heavens, that you would come…",
        verses: 12,
        run: ch64::run,
    },
    Chapter {
        book: "Isaiah",
        number: 65,
        title: "New heavens and a new earth promised",
        verses: 25,
        run: ch65::run,
    },
    Chapter {
        book: "Isaiah",
        number: 66,
        title: "Worship and the closing vision",
        verses: 24,
        run: ch66::run,
    },
];
