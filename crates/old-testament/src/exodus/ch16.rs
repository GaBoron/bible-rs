use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    let departed = w
        .exodus
        .camp
        .replace("Wilderness of Sin")
        .unwrap_or("the previous camp");
    w.exodus.wilderness_water_drinkable = None;
    t.note(1, format!("The congregation leaves {departed} for the wilderness of Sin on day fifteen of the second month."));
    t.note(2, "Israel complains against Moses and Aaron.");
    t.note(
        3,
        "The people recall eating their fill in Egypt and fear starvation in the wilderness.",
    );
    t.note(4, "The LORD promises daily bread from heaven to test whether Israel follows his instructions.");
    t.note(5, "The sixth day's portion will be double.");
    t.note(
        6,
        "Moses and Aaron say evening will vindicate the LORD's deliverance.",
    );
    t.note(
        7,
        "In the morning they will see his glory; he has heard their complaint.",
    );
    t.note(8, "Moses promises evening meat and morning bread, and redirects the complaint toward the LORD.");
    t.note(9, "Aaron is to call the congregation to draw near.");
    t.note(
        10,
        "They look toward the wilderness and see the LORD's glory in the cloud.",
    );
    t.note(11, "The LORD speaks to Moses.");
    t.note(
        12,
        "He repeats the promise of meat at evening and bread in the morning.",
    );
    t.note(
        13,
        "Quail cover the camp at evening, and in the morning dew lies around it.",
    );
    t.note(14, "After the dew lifts, fine flakes remain like frost.");
    t.note(
        15,
        "Israel asks what it is; Moses calls it bread from the LORD.",
    );
    w.exodus.manna_daily_omers_per_person = Some(1);
    t.note(
        16,
        "The command allots one omer per person, gathered by households.",
    );
    t.note(17, "Some gather more and some less.");
    t.note(
        18,
        "When measured, none has excess and none lacks what is needed.",
    );
    t.note(
        19,
        "Moses says not to leave the bread overnight on a common day.",
    );
    t.note(
        20,
        "Some leave it overnight anyway; it spoils, and Moses is angry.",
    );
    t.note(
        21,
        "They gather each morning before the sun melts what remains.",
    );
    let sixth_day = w.exodus.manna_daily_omers_per_person.map(|daily| daily * 2);
    w.exodus.sabbath_manna_portion = sixth_day.map(|double| double / 2);
    t.note(
        22,
        format!(
            "They gather {} omers each on the sixth day, and the leaders report it.",
            sixth_day.unwrap_or_default()
        ),
    );
    w.exodus.sabbath_observed = true;
    t.note(
        23,
        "Moses announces a Sabbath and orders them to keep the spare portion overnight.",
    );
    t.note(24, "The portion reserved for the Sabbath stays good.");
    let served = w.exodus.sabbath_manna_portion.take();
    t.note(25, format!("Moses tells them to eat the reserved {} omer on the Sabbath; there is none in the field.", served.unwrap_or_default()));
    t.note(26, "Manna is gathered for six days, not the seventh.");
    t.note(27, "Some nevertheless go out on day seven and find none.");
    t.note(
        28,
        "The LORD challenges the people's repeated refusal to listen.",
    );
    t.note(
        29,
        "The double portion provides for two days so Israel can stay at rest on day seven.",
    );
    t.note(30, "The people rest on the seventh day.");
    t.note(
        31,
        "Israel calls the bread manna; it is white and tastes like a wafer with honey.",
    );
    w.exodus.manna_memorial_omers = Some(1);
    t.note(
        32,
        "One omer is to be retained for later generations to see.",
    );
    t.note(
        33,
        "Moses tells Aaron to place the memorial portion in a pot before the LORD.",
    );
    t.note(
        34,
        "The narrator records where Aaron keeps it before the Testimony.",
    );
    // This is a retrospective duration; the company has not arrived in Canaan here.
    t.note(
        35,
        "The narrator looks ahead: Israel will eat manna for forty years, to the border of Canaan.",
    );
    t.note(36, "An omer is one tenth of an ephah.");
}
