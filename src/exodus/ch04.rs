use super::ch02::{MOSES_FATHER, MOSES_MOTHER};
use crate::{Trace, World};

pub(super) const STAFF: &str = "Moses’s staff of signs";
pub(super) const NEW_KING: &str = "Pharaoh (Moses)";

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(
        1,
        "Moses fears that Israel will deny the LORD appeared and refuse to listen.",
    );
    w.possessions("Moses", &[STAFF]);
    t.note(2, "Asked what he holds, Moses answers that it is a staff.");
    t.note(
        3,
        "At God's direction the staff becomes a snake, and Moses recoils.",
    );
    t.note(
        4,
        "The sign is reversed and the staff is in his hand again.",
    );
    t.note(
        5,
        "These signs attest that the God of Abraham, Isaac, and Jacob appeared to him.",
    );
    t.note(6, "A second sign leaves Moses's hand white with disease.");
    t.note(7, "The hand is restored to its normal appearance.");
    t.note(
        8,
        "The second sign is given for people who will not believe the first.",
    );
    t.note(9,"If both fail to persuade, the LORD gives a third sign involving water from the Nile becoming blood.");
    t.note(10, "Moses protests that he is slow of speech.");
    t.note(
        11,
        "The LORD asks who made the human mouth and who gives hearing and sight.",
    );
    t.note(
        12,
        "God tells him to go and promises guidance in what to say.",
    );
    t.note(13, "Moses pleads for someone else to be sent.");
    w.born("Aaron", "Aaron", &[MOSES_FATHER, MOSES_MOTHER]);
    t.note(14,"The LORD is angry and names Moses's Levite brother Aaron, a good speaker who is coming to meet him.");
    t.note(
        15,
        "Moses will give Aaron the words, and the LORD will guide both.",
    );
    w.exodus.spokesman = Some("Aaron");
    t.note(16, "Aaron will speak publicly on Moses's behalf.");
    t.note(17, "Moses is to carry the staff for the signs.");
    w.move_to("Moses", "Midian");
    t.note(18,"Moses asks his father-in-law to return to Egypt and see his kin; Jethro sends him in peace.");
    t.note(
        19,
        "The LORD says those who sought Moses's life are dead, and tells him to return.",
    );
    w.relocate(&["Moses", "Zipporah", "Gershom (Moses)"], "Road to Egypt");
    t.note(
        20,
        "Moses takes his wife, sons, and the staff on the return to Egypt.",
    );
    t.note(21,"God tells him to perform the signs for Pharaoh and warns that Pharaoh will refuse to let the people go.");
    t.note(22, "Moses is to say Israel is the LORD's firstborn.");
    t.note(23,"The message demands that the LORD's son be released to serve him and warns Pharaoh about his own firstborn.");
    t.note(
        24,
        "At a lodging place on the way, Moses is in danger when the LORD meets him.",
    );
    t.note(
        25,
        "Zipporah circumcises her son and speaks of a bridegroom of blood.",
    );
    // The passage does not name the child involved. Do not guess a particular son's identity.
    t.note(
        26,
        "The danger passes, and Zipporah connects her words to the circumcision.",
    );
    w.relocate(&["Moses", "Aaron"], "Horeb");
    t.note(27, "Aaron meets Moses at God's mountain and greets him.");
    t.note(
        28,
        "Moses tells Aaron God's words and the signs entrusted to him.",
    );
    w.relocate(&["Moses", "Aaron"], "Egypt");
    t.note(29, "Together they assemble the Israelite elders.");
    t.note(
        30,
        "Aaron relays the LORD's words and performs the signs in the people's sight.",
    );
    w.exodus.israel_receptive = true;
    t.note(
        31,
        "They believe that the LORD has seen their affliction, bow their heads, and worship.",
    );
}
