use bible_core::abraham::LabanServiceReport;
use crate::{Structure, Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(
        1,
        "Laban's sons accuse Jacob of acquiring his wealth from their father's property.",
    );
    t.note(
        2,
        "Jacob notices that Laban no longer regards him as before.",
    );
    t.note(3,"The LORD tells Jacob to return to his family and ancestral land, promising to be with him.");
    t.note(
        4,
        "Jacob calls Rachel and Leah out to the field with his flock.",
    );
    t.note(
        5,
        "He tells them Laban's attitude has changed, but his father's God has been with him.",
    );
    t.note(
        6,
        "They know that he served their father with all his strength.",
    );
    t.note(7,"Jacob says Laban deceived him and changed his wages ten times, though God did not let Laban harm him.");
    t.note(8,"Jacob says that when Laban named spotted or streaked stock as his wage, that is what the flock bore.");
    t.note(
        9,
        "He says God transferred their father's livestock to him.",
    );
    t.note(
        10,
        "Jacob recounts a dream of the breeding flock and marked male goats.",
    );
    t.note(11, "The angel calls Jacob in the dream, and Jacob answers.");
    t.note(
        12,
        "The angel points out the marked males and says that he saw all Laban did to Jacob.",
    );
    let remembered = w.bethel_vow.expect("Jacob's vow in Genesis 28");
    t.note(13,format!("The God of Bethel recalls {remembered}'s pillar and vow, and tells him to return to the land of his birth."));
    t.note(
        14,
        "Rachel and Leah ask whether any share remains for them in their father's house.",
    );
    t.note(
        15,
        "They say he treated them as foreigners, sold them, and consumed the money.",
    );
    t.note(
        16,
        "They regard the wealth as theirs and their children's and urge Jacob to do what God said.",
    );
    let mut household = vec!["Jacob", "Leah", "Rachel", "Zilpah", "Bilhah"];
    household.extend(w.children_of("Jacob"));
    w.relocate(&household, "Road to Canaan");
    t.note(17, "Jacob puts his wives and sons on camels.");
    t.note(
        18,
        "He sets out for Canaan with his livestock and the possessions acquired in Paddan Aram.",
    );
    // 31:19 and 34 name the property, but do not say that Jacob knows where it is.
    w.possessions("Rachel", &["Laban’s teraphim"]);
    t.note(
        19,
        "While Laban is away shearing, Rachel takes her father's household idols.",
    );
    t.note(20, "Jacob leaves without telling Laban.");
    w.relocate(&household, "Gilead");
    t.note(
        21,
        "Jacob crosses the River with his household and takes the road toward Gilead.",
    );
    t.note(22, "Laban hears of the flight on the third day.");
    t.note(
        23,
        "He pursues with his relatives and catches up in Gilead.",
    );
    t.note(
        24,
        "God warns Laban in a night dream how he may address Jacob.",
    );
    w.move_to("Laban", "Gilead");
    t.note(25, "Laban encamps with his relatives near Jacob's camp.");
    t.note(
        26,
        "Laban accuses Jacob of leaving secretly and carrying away his daughters like captives.",
    );
    t.note(
        27,
        "He says Jacob gave him no chance to see them off with music and rejoicing.",
    );
    t.note(
        28,
        "He says Jacob did not let him kiss his family goodbye and acted foolishly.",
    );
    t.note(
        29,
        "Laban says he could harm Jacob but was warned by Jacob's God.",
    );
    t.note(
        30,
        "He asks why Jacob stole his household gods, even if he longed for home.",
    );
    t.note(
        31,
        "Jacob says he feared Laban would take his daughters by force.",
    );
    t.note(32,"Unaware that Rachel took the idols, Jacob invites Laban to identify his property and puts the holder's life at stake.");
    t.note(
        33,
        "Laban searches Jacob's, Leah's, and the two servants' tents before entering Rachel's.",
    );
    t.note(
        34,
        "Rachel has concealed the idols and Laban does not find them.",
    );
    t.note(
        35,
        "She says she cannot rise before him; his search still fails.",
    );
    t.note(
        36,
        "Jacob angrily asks what offense could justify the pursuit.",
    );
    t.note(
        37,
        "He asks Laban to show the two families anything he actually recovered.",
    );
    t.note(38,"Jacob recounts twenty years without consuming Laban's rams or losing unborn young from the flock.");
    t.note(
        39,
        "He says he bore the loss of animals torn or stolen by day or night.",
    );
    t.note(
        40,
        "He describes heat by day, frost at night, and lost sleep.",
    );
    let marriage_years = w.jacob_service_years;
    // The speaker reports serial changes; the first agreement is not replaced
    // by a fictitious final rate or ten invented amendments.
    w.jacob_laban_service_report = Some(LabanServiceReport {
        household_service_years: 14, flock_service_years: 6, wage_changes_reported: 10,
    });
    w.jacob_service_years += 6;
    t.note(41,format!("Jacob counts {marriage_years} years for the two marriages and six for the flock, {} in all, with ten changes of wages.",w.jacob_service_years));
    t.note(42,"He says God saw his affliction and work and rebuked Laban, who would otherwise have sent him away empty.");
    t.note(43,"Laban still calls the daughters, children, and flocks his own, but asks what he can do to them now.");
    t.note(
        44,
        "He proposes a covenant to stand as witness between them.",
    );
    w.build("Gilead", "Galeed pillar", Structure::Pillar);
    t.note(45, "Jacob sets a stone up as a pillar.");
    w.build("Gilead", "Galeed heap", Structure::Pillar);
    t.note(
        46,
        "His relatives gather stones into a heap and eat beside it.",
    );
    t.note(
        47,
        "Laban names the heap Jegar Sahadutha; Jacob calls it Galeed.",
    );
    t.note(
        48,
        "Laban calls the heap a witness, explaining the name Galeed.",
    );
    t.note(49,"Mizpah also commemorates his appeal for the LORD to watch between them when they are apart.");
    t.note(
        50,
        "He appeals to God as witness if Jacob mistreats his daughters or takes additional wives.",
    );
    t.note(
        51,
        "Laban points to the heap and pillar as the marks between them.",
    );
    w.agreements.insert(("Jacob", "Laban", "Gilead"));
    t.note(
        52,
        "The marks witness that neither will cross them to harm the other.",
    );
    t.note(
        53,
        "Laban invokes the God of Abraham and Nahor as judge; Jacob swears by the Fear of Isaac.",
    );
    t.note(
        54,
        "Jacob makes an offering and eats with his relatives. They stay overnight in the mountain.",
    );
    w.move_to("Laban", "Laban’s household");
    t.note(
        55,
        "Laban kisses and blesses his family in the morning and returns home.",
    );
}
