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
mod ch100;
mod ch101;
mod ch102;
mod ch103;
mod ch104;
mod ch105;
mod ch106;
mod ch107;
mod ch108;
mod ch109;
mod ch11;
mod ch110;
mod ch111;
mod ch112;
mod ch113;
mod ch114;
mod ch115;
mod ch116;
mod ch117;
mod ch118;
mod ch119;
mod ch12;
mod ch120;
mod ch121;
mod ch122;
mod ch123;
mod ch124;
mod ch125;
mod ch126;
mod ch127;
mod ch128;
mod ch129;
mod ch13;
mod ch130;
mod ch131;
mod ch132;
mod ch133;
mod ch134;
mod ch135;
mod ch136;
mod ch137;
mod ch138;
mod ch139;
mod ch14;
mod ch140;
mod ch141;
mod ch142;
mod ch143;
mod ch144;
mod ch145;
mod ch146;
mod ch147;
mod ch148;
mod ch149;
mod ch15;
mod ch150;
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
mod ch67;
mod ch68;
mod ch69;
mod ch70;
mod ch71;
mod ch72;
mod ch73;
mod ch74;
mod ch75;
mod ch76;
mod ch77;
mod ch78;
mod ch79;
mod ch80;
mod ch81;
mod ch82;
mod ch83;
mod ch84;
mod ch85;
mod ch86;
mod ch87;
mod ch88;
mod ch89;
mod ch90;
mod ch91;
mod ch92;
mod ch93;
mod ch94;
mod ch95;
mod ch96;
mod ch97;
mod ch98;
mod ch99;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Psalms",
        number: 1,
        title: "Blessed is the man who doesn’t walk in the counsel…",
        verses: 6,
        run: ch01::run,
    },
    Chapter {
        book: "Psalms",
        number: 2,
        title: "Why do the nations rage, and the peoples plot a…",
        verses: 12,
        run: ch02::run,
    },
    Chapter {
        book: "Psalms",
        number: 3,
        title: "A Psalm by David, when he fled from Absalom his son.",
        verses: 8,
        run: ch03::run,
    },
    Chapter {
        book: "Psalms",
        number: 4,
        title: "For the Chief Musician; on stringed instruments. A Psalm by David.",
        verses: 8,
        run: ch04::run,
    },
    Chapter {
        book: "Psalms",
        number: 5,
        title: "For the Chief Musician, with the flutes. A Psalm by David.",
        verses: 12,
        run: ch05::run,
    },
    Chapter {
        book: "Psalms",
        number: 6,
        title: "For the Chief Musician; on stringed instruments, upon the eight-stringed lyre. A Psalm by David.",
        verses: 10,
        run: ch06::run,
    },
    Chapter {
        book: "Psalms",
        number: 7,
        title: "A meditation by David, which he sang to the LORD, concerning the words of Cush, the Benjamite.",
        verses: 17,
        run: ch07::run,
    },
    Chapter {
        book: "Psalms",
        number: 8,
        title: "For the Chief Musician; on an instrument of Gath. A Psalm by David.",
        verses: 9,
        run: ch08::run,
    },
    Chapter {
        book: "Psalms",
        number: 9,
        title: "For the Chief Musician. Set to “The Death of the Son.” A Psalm by David.",
        verses: 20,
        run: ch09::run,
    },
    Chapter {
        book: "Psalms",
        number: 10,
        title: "Why do you stand far off, LORD? Why do you…",
        verses: 18,
        run: ch10::run,
    },
    Chapter {
        book: "Psalms",
        number: 11,
        title: "For the Chief Musician. By David.",
        verses: 7,
        run: ch11::run,
    },
    Chapter {
        book: "Psalms",
        number: 12,
        title: "For the Chief Musician; upon an eight-stringed lyre. A Psalm of David.",
        verses: 8,
        run: ch12::run,
    },
    Chapter {
        book: "Psalms",
        number: 13,
        title: "For the Chief Musician. A Psalm by David.",
        verses: 6,
        run: ch13::run,
    },
    Chapter {
        book: "Psalms",
        number: 14,
        title: "For the Chief Musician. By David.",
        verses: 7,
        run: ch14::run,
    },
    Chapter {
        book: "Psalms",
        number: 15,
        title: "A Psalm by David.",
        verses: 5,
        run: ch15::run,
    },
    Chapter {
        book: "Psalms",
        number: 16,
        title: "A Poem by David.",
        verses: 11,
        run: ch16::run,
    },
    Chapter {
        book: "Psalms",
        number: 17,
        title: "A Prayer by David.",
        verses: 15,
        run: ch17::run,
    },
    Chapter {
        book: "Psalms",
        number: 18,
        title: "For the Chief Musician. By David the servant of the LORD, who spoke to the LORD the words of this song in the day that the LORD delivered him from the hand of all his enemies, and from the hand of Saul. He said,",
        verses: 50,
        run: ch18::run,
    },
    Chapter {
        book: "Psalms",
        number: 19,
        title: "For the Chief Musician. A Psalm by David.",
        verses: 14,
        run: ch19::run,
    },
    Chapter {
        book: "Psalms",
        number: 20,
        title: "For the Chief Musician. A Psalm by David.",
        verses: 9,
        run: ch20::run,
    },
    Chapter {
        book: "Psalms",
        number: 21,
        title: "For the Chief Musician. A Psalm by David.",
        verses: 13,
        run: ch21::run,
    },
    Chapter {
        book: "Psalms",
        number: 22,
        title: "For the Chief Musician; set to “The Doe of the Morning.” A Psalm by David.",
        verses: 31,
        run: ch22::run,
    },
    Chapter {
        book: "Psalms",
        number: 23,
        title: "A Psalm by David.",
        verses: 6,
        run: ch23::run,
    },
    Chapter {
        book: "Psalms",
        number: 24,
        title: "A Psalm by David.",
        verses: 10,
        run: ch24::run,
    },
    Chapter {
        book: "Psalms",
        number: 25,
        title: "By David.",
        verses: 22,
        run: ch25::run,
    },
    Chapter {
        book: "Psalms",
        number: 26,
        title: "By David.",
        verses: 12,
        run: ch26::run,
    },
    Chapter {
        book: "Psalms",
        number: 27,
        title: "By David.",
        verses: 14,
        run: ch27::run,
    },
    Chapter {
        book: "Psalms",
        number: 28,
        title: "By David.",
        verses: 9,
        run: ch28::run,
    },
    Chapter {
        book: "Psalms",
        number: 29,
        title: "A Psalm by David.",
        verses: 11,
        run: ch29::run,
    },
    Chapter {
        book: "Psalms",
        number: 30,
        title: "A Psalm. A Song for the Dedication of the Temple. By David.",
        verses: 12,
        run: ch30::run,
    },
    Chapter {
        book: "Psalms",
        number: 31,
        title: "For the Chief Musician. A Psalm by David.",
        verses: 24,
        run: ch31::run,
    },
    Chapter {
        book: "Psalms",
        number: 32,
        title: "By David. A contemplative psalm.",
        verses: 11,
        run: ch32::run,
    },
    Chapter {
        book: "Psalms",
        number: 33,
        title: "Rejoice in the LORD, you righteous! Praise is fitting for…",
        verses: 22,
        run: ch33::run,
    },
    Chapter {
        book: "Psalms",
        number: 34,
        title: "By David; when he pretended to be insane before Abimelech, who drove him away, and he departed.",
        verses: 22,
        run: ch34::run,
    },
    Chapter {
        book: "Psalms",
        number: 35,
        title: "By David.",
        verses: 28,
        run: ch35::run,
    },
    Chapter {
        book: "Psalms",
        number: 36,
        title: "For the Chief Musician. By David, the servant of the LORD.",
        verses: 12,
        run: ch36::run,
    },
    Chapter {
        book: "Psalms",
        number: 37,
        title: "By David.",
        verses: 40,
        run: ch37::run,
    },
    Chapter {
        book: "Psalms",
        number: 38,
        title: "A Psalm by David, for a memorial.",
        verses: 22,
        run: ch38::run,
    },
    Chapter {
        book: "Psalms",
        number: 39,
        title: "For the Chief Musician. For Jeduthun. A Psalm by David.",
        verses: 13,
        run: ch39::run,
    },
    Chapter {
        book: "Psalms",
        number: 40,
        title: "For the Chief Musician. A Psalm by David.",
        verses: 17,
        run: ch40::run,
    },
    Chapter {
        book: "Psalms",
        number: 41,
        title: "For the Chief Musician. A Psalm by David.",
        verses: 13,
        run: ch41::run,
    },
    Chapter {
        book: "Psalms",
        number: 42,
        title: "For the Chief Musician. A contemplation by the sons of Korah.",
        verses: 11,
        run: ch42::run,
    },
    Chapter {
        book: "Psalms",
        number: 43,
        title: "Vindicate me, God, and plead my cause against an ungodly…",
        verses: 5,
        run: ch43::run,
    },
    Chapter {
        book: "Psalms",
        number: 44,
        title: "For the Chief Musician. By the sons of Korah. A contemplative psalm.",
        verses: 26,
        run: ch44::run,
    },
    Chapter {
        book: "Psalms",
        number: 45,
        title: "For the Chief Musician. Set to “The Lilies.” A contemplation by the sons of Korah. A wedding song.",
        verses: 17,
        run: ch45::run,
    },
    Chapter {
        book: "Psalms",
        number: 46,
        title: "For the Chief Musician. By the sons of Korah. According to Alamoth.",
        verses: 11,
        run: ch46::run,
    },
    Chapter {
        book: "Psalms",
        number: 47,
        title: "For the Chief Musician. A Psalm by the sons of Korah.",
        verses: 9,
        run: ch47::run,
    },
    Chapter {
        book: "Psalms",
        number: 48,
        title: "A Song. A Psalm by the sons of Korah.",
        verses: 14,
        run: ch48::run,
    },
    Chapter {
        book: "Psalms",
        number: 49,
        title: "For the Chief Musician. A Psalm by the sons of Korah.",
        verses: 20,
        run: ch49::run,
    },
    Chapter {
        book: "Psalms",
        number: 50,
        title: "A Psalm by Asaph.",
        verses: 23,
        run: ch50::run,
    },
    Chapter {
        book: "Psalms",
        number: 51,
        title: "For the Chief Musician. A Psalm by David, when Nathan the prophet came to him, after he had gone in to Bathsheba.",
        verses: 19,
        run: ch51::run,
    },
    Chapter {
        book: "Psalms",
        number: 52,
        title: "For the Chief Musician. A contemplation by David, when Doeg the Edomite came and told Saul, “David has come to Ahimelech’s house.”",
        verses: 9,
        run: ch52::run,
    },
    Chapter {
        book: "Psalms",
        number: 53,
        title: "For the Chief Musician. To the tune of “Mahalath.” A contemplation by David.",
        verses: 6,
        run: ch53::run,
    },
    Chapter {
        book: "Psalms",
        number: 54,
        title: "For the Chief Musician. On stringed instruments. A contemplation by David, when the Ziphites came and said to Saul, “Isn’t David hiding himself among us?”",
        verses: 7,
        run: ch54::run,
    },
    Chapter {
        book: "Psalms",
        number: 55,
        title: "For the Chief Musician. On stringed instruments. A contemplation by David.",
        verses: 23,
        run: ch55::run,
    },
    Chapter {
        book: "Psalms",
        number: 56,
        title: "For the Chief Musician. To the tune of “Silent Dove in Distant Lands.” A poem by David, when the Philistines seized him in Gath.",
        verses: 13,
        run: ch56::run,
    },
    Chapter {
        book: "Psalms",
        number: 57,
        title: "For the Chief Musician. To the tune of “Do Not Destroy.” A poem by David, when he fled from Saul, in the cave.",
        verses: 11,
        run: ch57::run,
    },
    Chapter {
        book: "Psalms",
        number: 58,
        title: "For the Chief Musician. To the tune of “Do Not Destroy.” A poem by David.",
        verses: 11,
        run: ch58::run,
    },
    Chapter {
        book: "Psalms",
        number: 59,
        title: "For the Chief Musician. To the tune of “Do Not Destroy.” A poem by David, when Saul sent, and they watched the house to kill him.",
        verses: 17,
        run: ch59::run,
    },
    Chapter {
        book: "Psalms",
        number: 60,
        title: "For the Chief Musician. To the tune of “The Lily of the Covenant.” A teaching poem by David, when he fought with Aram Naharaim and with Aram Zobah, and Joab returned, and killed twelve thousand of Edom in the Valley of Salt.",
        verses: 12,
        run: ch60::run,
    },
    Chapter {
        book: "Psalms",
        number: 61,
        title: "For the Chief Musician. For a stringed instrument. By David.",
        verses: 8,
        run: ch61::run,
    },
    Chapter {
        book: "Psalms",
        number: 62,
        title: "For the Chief Musician. To Jeduthun. A Psalm by David.",
        verses: 12,
        run: ch62::run,
    },
    Chapter {
        book: "Psalms",
        number: 63,
        title: "A Psalm by David, when he was in the desert of Judah.",
        verses: 11,
        run: ch63::run,
    },
    Chapter {
        book: "Psalms",
        number: 64,
        title: "For the Chief Musician. A Psalm by David.",
        verses: 10,
        run: ch64::run,
    },
    Chapter {
        book: "Psalms",
        number: 65,
        title: "For the Chief Musician. A Psalm by David. A song.",
        verses: 13,
        run: ch65::run,
    },
    Chapter {
        book: "Psalms",
        number: 66,
        title: "For the Chief Musician. A song. A Psalm.",
        verses: 20,
        run: ch66::run,
    },
    Chapter {
        book: "Psalms",
        number: 67,
        title: "For the Chief Musician. With stringed instruments. A Psalm. A song.",
        verses: 7,
        run: ch67::run,
    },
    Chapter {
        book: "Psalms",
        number: 68,
        title: "For the Chief Musician. A Psalm by David. A song.",
        verses: 35,
        run: ch68::run,
    },
    Chapter {
        book: "Psalms",
        number: 69,
        title: "For the Chief Musician. To the tune of “Lilies.” By David.",
        verses: 36,
        run: ch69::run,
    },
    Chapter {
        book: "Psalms",
        number: 70,
        title: "For the Chief Musician. By David. A reminder.",
        verses: 5,
        run: ch70::run,
    },
    Chapter {
        book: "Psalms",
        number: 71,
        title: "In you, LORD, I take refuge. Never let me be…",
        verses: 24,
        run: ch71::run,
    },
    Chapter {
        book: "Psalms",
        number: 72,
        title: "By Solomon.",
        verses: 20,
        run: ch72::run,
    },
    Chapter {
        book: "Psalms",
        number: 73,
        title: "A Psalm by Asaph.",
        verses: 28,
        run: ch73::run,
    },
    Chapter {
        book: "Psalms",
        number: 74,
        title: "A contemplation by Asaph.",
        verses: 23,
        run: ch74::run,
    },
    Chapter {
        book: "Psalms",
        number: 75,
        title: "For the Chief Musician. To the tune of “Do Not Destroy.” A Psalm by Asaph. A song.",
        verses: 10,
        run: ch75::run,
    },
    Chapter {
        book: "Psalms",
        number: 76,
        title: "For the Chief Musician. On stringed instruments. A Psalm by Asaph. A song.",
        verses: 12,
        run: ch76::run,
    },
    Chapter {
        book: "Psalms",
        number: 77,
        title: "For the Chief Musician. To Jeduthun. A Psalm by Asaph.",
        verses: 20,
        run: ch77::run,
    },
    Chapter {
        book: "Psalms",
        number: 78,
        title: "A contemplation by Asaph.",
        verses: 72,
        run: ch78::run,
    },
    Chapter {
        book: "Psalms",
        number: 79,
        title: "A Psalm by Asaph.",
        verses: 13,
        run: ch79::run,
    },
    Chapter {
        book: "Psalms",
        number: 80,
        title: "For the Chief Musician. To the tune of “The Lilies of the Covenant.” A Psalm by Asaph.",
        verses: 19,
        run: ch80::run,
    },
    Chapter {
        book: "Psalms",
        number: 81,
        title: "For the Chief Musician. On an instrument of Gath. By Asaph.",
        verses: 16,
        run: ch81::run,
    },
    Chapter {
        book: "Psalms",
        number: 82,
        title: "A Psalm by Asaph.",
        verses: 8,
        run: ch82::run,
    },
    Chapter {
        book: "Psalms",
        number: 83,
        title: "A song. A Psalm by Asaph.",
        verses: 18,
        run: ch83::run,
    },
    Chapter {
        book: "Psalms",
        number: 84,
        title: "For the Chief Musician. On an instrument of Gath. A Psalm by the sons of Korah.",
        verses: 12,
        run: ch84::run,
    },
    Chapter {
        book: "Psalms",
        number: 85,
        title: "For the Chief Musician. A Psalm by the sons of Korah.",
        verses: 13,
        run: ch85::run,
    },
    Chapter {
        book: "Psalms",
        number: 86,
        title: "A Prayer by David.",
        verses: 17,
        run: ch86::run,
    },
    Chapter {
        book: "Psalms",
        number: 87,
        title: "A Psalm by the sons of Korah; a Song.",
        verses: 7,
        run: ch87::run,
    },
    Chapter {
        book: "Psalms",
        number: 88,
        title: "A Song. A Psalm by the sons of Korah. For the Chief Musician. To the tune of “The Suffering of Affliction.” A contemplation by Heman, the Ezrahite.",
        verses: 18,
        run: ch88::run,
    },
    Chapter {
        book: "Psalms",
        number: 89,
        title: "A contemplation by Ethan, the Ezrahite.",
        verses: 52,
        run: ch89::run,
    },
    Chapter {
        book: "Psalms",
        number: 90,
        title: "A Prayer by Moses, the man of God.",
        verses: 17,
        run: ch90::run,
    },
    Chapter {
        book: "Psalms",
        number: 91,
        title: "He who dwells in the secret place of the Most…",
        verses: 16,
        run: ch91::run,
    },
    Chapter {
        book: "Psalms",
        number: 92,
        title: "A Psalm. A song for the Sabbath day.",
        verses: 15,
        run: ch92::run,
    },
    Chapter {
        book: "Psalms",
        number: 93,
        title: "The LORD reigns! He is clothed with majesty! The LORD…",
        verses: 5,
        run: ch93::run,
    },
    Chapter {
        book: "Psalms",
        number: 94,
        title: "LORD, you God to whom vengeance belongs, you God to…",
        verses: 23,
        run: ch94::run,
    },
    Chapter {
        book: "Psalms",
        number: 95,
        title: "Oh come, let’s sing to the LORD. Let’s shout aloud…",
        verses: 11,
        run: ch95::run,
    },
    Chapter {
        book: "Psalms",
        number: 96,
        title: "Sing to the LORD a new song! Sing to the…",
        verses: 13,
        run: ch96::run,
    },
    Chapter {
        book: "Psalms",
        number: 97,
        title: "The LORD reigns! Let the earth rejoice! Let the multitude…",
        verses: 12,
        run: ch97::run,
    },
    Chapter {
        book: "Psalms",
        number: 98,
        title: "A Psalm.",
        verses: 9,
        run: ch98::run,
    },
    Chapter {
        book: "Psalms",
        number: 99,
        title: "The LORD reigns! Let the peoples tremble. He sits enthroned…",
        verses: 9,
        run: ch99::run,
    },
    Chapter {
        book: "Psalms",
        number: 100,
        title: "A Psalm of thanksgiving.",
        verses: 5,
        run: ch100::run,
    },
    Chapter {
        book: "Psalms",
        number: 101,
        title: "A Psalm by David.",
        verses: 8,
        run: ch101::run,
    },
    Chapter {
        book: "Psalms",
        number: 102,
        title: "A Prayer of the afflicted, when he is overwhelmed and pours out his complaint before the LORD.",
        verses: 28,
        run: ch102::run,
    },
    Chapter {
        book: "Psalms",
        number: 103,
        title: "By David.",
        verses: 22,
        run: ch103::run,
    },
    Chapter {
        book: "Psalms",
        number: 104,
        title: "Bless the LORD, my soul. The LORD, my God, you…",
        verses: 35,
        run: ch104::run,
    },
    Chapter {
        book: "Psalms",
        number: 105,
        title: "Give thanks to the LORD! Call on his name! Make…",
        verses: 45,
        run: ch105::run,
    },
    Chapter {
        book: "Psalms",
        number: 106,
        title: "Praise the LORD! Give thanks to the LORD, for he…",
        verses: 48,
        run: ch106::run,
    },
    Chapter {
        book: "Psalms",
        number: 107,
        title: "Give thanks to the LORD, for he is good, for…",
        verses: 43,
        run: ch107::run,
    },
    Chapter {
        book: "Psalms",
        number: 108,
        title: "A Song. A Psalm by David.",
        verses: 13,
        run: ch108::run,
    },
    Chapter {
        book: "Psalms",
        number: 109,
        title: "For the Chief Musician. A Psalm by David.",
        verses: 31,
        run: ch109::run,
    },
    Chapter {
        book: "Psalms",
        number: 110,
        title: "A Psalm by David.",
        verses: 7,
        run: ch110::run,
    },
    Chapter {
        book: "Psalms",
        number: 111,
        title: "Praise the LORD! I will give thanks to the LORD…",
        verses: 10,
        run: ch111::run,
    },
    Chapter {
        book: "Psalms",
        number: 112,
        title: "Praise the LORD! Blessed is the man who fears the…",
        verses: 10,
        run: ch112::run,
    },
    Chapter {
        book: "Psalms",
        number: 113,
        title: "Praise the LORD! Praise, you servants of the LORD, praise…",
        verses: 9,
        run: ch113::run,
    },
    Chapter {
        book: "Psalms",
        number: 114,
        title: "When Israel went out of Egypt, the house of Jacob…",
        verses: 8,
        run: ch114::run,
    },
    Chapter {
        book: "Psalms",
        number: 115,
        title: "Not to us, LORD, not to us, but to your…",
        verses: 18,
        run: ch115::run,
    },
    Chapter {
        book: "Psalms",
        number: 116,
        title: "I love the LORD, because he listens to my voice…",
        verses: 19,
        run: ch116::run,
    },
    Chapter {
        book: "Psalms",
        number: 117,
        title: "Praise the LORD, all you nations! Extol him, all you…",
        verses: 2,
        run: ch117::run,
    },
    Chapter {
        book: "Psalms",
        number: 118,
        title: "Give thanks to the LORD, for he is good, for…",
        verses: 29,
        run: ch118::run,
    },
    Chapter {
        book: "Psalms",
        number: 119,
        title: "ALEPH BETH GIMEL DALETH HE VAV ZAYIN HETH TETH YODH KAPH LAMEDH MEM NUN SAMEKH AYIN PE TZADHE QOPH RESH SIN AND SHIN TAV",
        verses: 176,
        run: ch119::run,
    },
    Chapter {
        book: "Psalms",
        number: 120,
        title: "A Song of Ascents.",
        verses: 7,
        run: ch120::run,
    },
    Chapter {
        book: "Psalms",
        number: 121,
        title: "A Song of Ascents.",
        verses: 8,
        run: ch121::run,
    },
    Chapter {
        book: "Psalms",
        number: 122,
        title: "A Song of Ascents. By David.",
        verses: 9,
        run: ch122::run,
    },
    Chapter {
        book: "Psalms",
        number: 123,
        title: "A Song of Ascents.",
        verses: 4,
        run: ch123::run,
    },
    Chapter {
        book: "Psalms",
        number: 124,
        title: "A Song of Ascents. By David.",
        verses: 8,
        run: ch124::run,
    },
    Chapter {
        book: "Psalms",
        number: 125,
        title: "A Song of Ascents.",
        verses: 5,
        run: ch125::run,
    },
    Chapter {
        book: "Psalms",
        number: 126,
        title: "A Song of Ascents.",
        verses: 6,
        run: ch126::run,
    },
    Chapter {
        book: "Psalms",
        number: 127,
        title: "A Song of Ascents. By Solomon.",
        verses: 5,
        run: ch127::run,
    },
    Chapter {
        book: "Psalms",
        number: 128,
        title: "A Song of Ascents.",
        verses: 6,
        run: ch128::run,
    },
    Chapter {
        book: "Psalms",
        number: 129,
        title: "A Song of Ascents.",
        verses: 8,
        run: ch129::run,
    },
    Chapter {
        book: "Psalms",
        number: 130,
        title: "A Song of Ascents.",
        verses: 8,
        run: ch130::run,
    },
    Chapter {
        book: "Psalms",
        number: 131,
        title: "A Song of Ascents. By David.",
        verses: 3,
        run: ch131::run,
    },
    Chapter {
        book: "Psalms",
        number: 132,
        title: "A Song of Ascents.",
        verses: 18,
        run: ch132::run,
    },
    Chapter {
        book: "Psalms",
        number: 133,
        title: "A Song of Ascents. By David.",
        verses: 3,
        run: ch133::run,
    },
    Chapter {
        book: "Psalms",
        number: 134,
        title: "A Song of Ascents.",
        verses: 3,
        run: ch134::run,
    },
    Chapter {
        book: "Psalms",
        number: 135,
        title: "Praise the LORD! Praise the LORD’s name! Praise him, you…",
        verses: 21,
        run: ch135::run,
    },
    Chapter {
        book: "Psalms",
        number: 136,
        title: "Give thanks to the LORD, for he is good, for…",
        verses: 26,
        run: ch136::run,
    },
    Chapter {
        book: "Psalms",
        number: 137,
        title: "By the rivers of Babylon, there we sat down. Yes…",
        verses: 9,
        run: ch137::run,
    },
    Chapter {
        book: "Psalms",
        number: 138,
        title: "By David.",
        verses: 8,
        run: ch138::run,
    },
    Chapter {
        book: "Psalms",
        number: 139,
        title: "For the Chief Musician. A Psalm by David.",
        verses: 24,
        run: ch139::run,
    },
    Chapter {
        book: "Psalms",
        number: 140,
        title: "For the Chief Musician. A Psalm by David.",
        verses: 13,
        run: ch140::run,
    },
    Chapter {
        book: "Psalms",
        number: 141,
        title: "A Psalm by David.",
        verses: 10,
        run: ch141::run,
    },
    Chapter {
        book: "Psalms",
        number: 142,
        title: "A contemplation by David, when he was in the cave. A Prayer.",
        verses: 7,
        run: ch142::run,
    },
    Chapter {
        book: "Psalms",
        number: 143,
        title: "A Psalm by David.",
        verses: 12,
        run: ch143::run,
    },
    Chapter {
        book: "Psalms",
        number: 144,
        title: "By David.",
        verses: 15,
        run: ch144::run,
    },
    Chapter {
        book: "Psalms",
        number: 145,
        title: "A praise psalm by David.",
        verses: 21,
        run: ch145::run,
    },
    Chapter {
        book: "Psalms",
        number: 146,
        title: "Praise the LORD! Praise the LORD, my soul.",
        verses: 10,
        run: ch146::run,
    },
    Chapter {
        book: "Psalms",
        number: 147,
        title: "Praise the LORD, for it is good to sing praises…",
        verses: 20,
        run: ch147::run,
    },
    Chapter {
        book: "Psalms",
        number: 148,
        title: "Praise the LORD! Praise the LORD from the heavens! Praise…",
        verses: 14,
        run: ch148::run,
    },
    Chapter {
        book: "Psalms",
        number: 149,
        title: "Praise the LORD! Sing to the LORD a new song…",
        verses: 9,
        run: ch149::run,
    },
    Chapter {
        book: "Psalms",
        number: 150,
        title: "Praise the LORD! Praise God in his sanctuary! Praise him…",
        verses: 6,
        run: ch150::run,
    },
];
