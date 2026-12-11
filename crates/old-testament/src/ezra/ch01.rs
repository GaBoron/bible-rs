use crate::{Trace, World};
use bible_core::ezra_state::{VesselKind::*, VesselReturn};

pub fn run(w: &mut World, t: &mut Trace) {
    super::trace_verses(VERSES, t, |v| match v {
        2 => {
            w.ezra.return_permission_reused = w.chronicles2.rebuild_permission_from == Some("Cyrus")
        }
        7 => w.ezra.first_vessel_return = Some(VesselReturn::released_by("Cyrus")),
        8 => {
            w.record("Mithredath (Cyrus's treasurer)", "Mithredath");
            w.record("Sheshbazzar", "Sheshbazzar");
            w.possessions("Sheshbazzar", &["returned temple vessels"]);
            if let Some(returned) = &mut w.ezra.first_vessel_return {
                returned.counted_by = Some("Mithredath (Cyrus's treasurer)");
                returned.entrusted_to = Some("Sheshbazzar");
            }
        }
        9 => {
            if let Some(returned) = &mut w.ezra.first_vessel_return {
                returned.line_items.extend([(GoldPlatter, 30), (SilverPlatter, 1000), (Knife, 29)]);
            }
        }
        10 => {
            if let Some(returned) = &mut w.ezra.first_vessel_return {
                returned.line_items.extend([(GoldBowl, 30), (SecondKindSilverBowl, 410), (OtherVessel, 1000)]);
            }
        }
        11 => {
            if let Some(returned) = &mut w.ezra.first_vessel_return {
                returned.reported_total = Some(5400);
                returned.carried_to = Some("Jerusalem");
            }
        }
        _ => {}
    });
}

// World English Bible (engwebp), public domain.
const VERSES: &[&str] = &[
    "Now in the first year of Cyrus king of Persia, that the LORD’s word by Jeremiah’s mouth might be accomplished, the LORD stirred up the spirit of Cyrus king of Persia, so that he made a proclamation throughout all his kingdom, and put it also in writing, saying,",
    "“Cyrus king of Persia says, ‘The LORD, the God of heaven, has given me all the kingdoms of the earth; and he has commanded me to build him a house in Jerusalem, which is in Judah.",
    "Whoever there is among you of all his people, may his God be with him, and let him go up to Jerusalem, which is in Judah, and build the house of the LORD, the God of Israel (he is God), which is in Jerusalem.",
    "Whoever is left, in any place where he lives, let the men of his place help him with silver, with gold, with goods, and with animals, in addition to the free will offering for God’s house which is in Jerusalem.’”",
    "Then the heads of fathers’ households of Judah and Benjamin, the priests and the Levites, all whose spirit God had stirred to go up, rose up to build the LORD’s house which is in Jerusalem.",
    "All those who were around them strengthened their hands with vessels of silver, with gold, with goods, with animals, and with precious things, in addition to all that was willingly offered.",
    "Also Cyrus the king brought out the vessels of the LORD’s house, which Nebuchadnezzar had brought out of Jerusalem, and had put in the house of his gods;",
    "even those, Cyrus king of Persia brought out by the hand of Mithredath the treasurer, and counted them out to Sheshbazzar the prince of Judah.",
    "This is the number of them: thirty platters of gold, one thousand platters of silver, twenty-nine knives,",
    "thirty bowls of gold, four hundred ten silver bowls of a second kind, and one thousand other vessels.",
    "All the vessels of gold and of silver were five thousand four hundred. Sheshbazzar brought all these up when the captives were brought up from Babylon to Jerusalem.",
];
