use bible_rs::references::ReferenceSource;
use bible_rs::{CHAPTERS, Chapter, World, chapter, passion::PassionEvent};
use std::{env, process::ExitCode};

fn lookup(book: &str, number: &str) -> Option<Chapter> {
    number.parse().ok().and_then(|number| chapter(book, number))
}

fn at_chapter(book: &str, number: &str, query: impl FnOnce(Chapter) -> ExitCode) -> ExitCode {
    if let Some(chapter) = lookup(book, number) {
        query(chapter)
    } else {
        eprintln!("Chapter not implemented; use --list.");
        ExitCode::FAILURE
    }
}

fn person(world: &World, name: &str) -> ExitCode {
    let mut found = false;
    for (id, person) in world.people() {
        if id.eq_ignore_ascii_case(name)
            || person.name.eq_ignore_ascii_case(name)
            || person
                .aliases
                .iter()
                .any(|alias| alias.eq_ignore_ascii_case(name))
        {
            found = true;
            println!("{id}: {person:#?}");
        }
    }
    if found {
        ExitCode::SUCCESS
    } else {
        eprintln!("No matching person at this point in the canon.");
        ExitCode::FAILURE
    }
}

fn event(world: &World, name: &str) -> ExitCode {
    if name == "lot-rescued" {
        if let Some(rescue) = &world.lot_rescue {
            println!("Genesis 14:12–16: {} {:?}", rescue.captive, rescue.stage);
            if let Some(count) = rescue.trained_household_members {
                println!("Trained household members: {count}");
            }
            println!("Named allies: {}", rescue.neighbors_who_went.join(", "));
            return ExitCode::SUCCESS;
        }
        eprintln!("No Lot rescue narrative recorded by this chapter.");
        return ExitCode::FAILURE;
    }
    let key = match name {
        "jesus-arrested" => PassionEvent::JesusArrested,
        "barabbas-released" => PassionEvent::BarabbasReleased,
        "jesus-died" => PassionEvent::JesusDied,
        "jesus-buried" => PassionEvent::JesusBuried,
        "jesus-rose" => PassionEvent::JesusRose,
        "jesus-ascended" => PassionEvent::JesusAscended,
        _ => {
            eprintln!(
                "Choose: lot-rescued, jesus-arrested, barabbas-released, jesus-died, jesus-buried, jesus-rose, jesus-ascended."
            );
            return ExitCode::from(2);
        }
    };
    let Some(record) = world.passion.event(key) else {
        eprintln!("No attestation recorded by this chapter.");
        return ExitCode::FAILURE;
    };
    if let Some(w) = record.applied_at {
        println!("Applied in {} {}:{}", w.book.name(), w.chapter, w.verse);
    } else {
        println!("Not applied at this point in the canon.");
    }
    for witness in &record.witnesses {
        println!(
            "{} {}:{} {:?}",
            witness.book.name(),
            witness.chapter,
            witness.verse,
            witness.kind
        );
        if let Some(details) = record.arrest_details.get(witness) {
            for evidence in details {
                println!(
                    "  {} {}:{} {:?}",
                    witness.book.name(),
                    witness.chapter,
                    evidence.verse,
                    evidence.detail
                );
            }
        }
        if let Some(details) = record.ascension_details.get(witness) {
            for evidence in details {
                println!(
                    "  {} {}:{} {:?}",
                    witness.book.name(),
                    witness.chapter,
                    evidence.verse,
                    evidence.detail
                );
            }
        }
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [flag] if flag == "--list" => {
            for chapter in CHAPTERS {
                println!("{chapter}");
            }
            ExitCode::SUCCESS
        }
        [flag, book, number] if flag == "--world" => at_chapter(book, number, |c| {
            println!("{c}\n{:#?}", c.execute().world);
            ExitCode::SUCCESS
        }),
        [flag, book, number] if flag == "--passages" => at_chapter(book, number, |c| {
            let execution = c.execute();
            println!("{c}");
            if execution.trace.passages().is_empty() && execution.trace.stanzas().is_empty() {
                println!("No structured passage ranges recorded for this chapter.");
            }
            for span in execution.trace.passages() {
                println!("{}–{} {:?}", span.first_verse, span.last_verse, span.kind);
            }
            for stanza in execution.trace.stanzas() {
                println!(
                    "{}–{} {:?}",
                    stanza.first_verse, stanza.last_verse, stanza.letter
                );
            }
            ExitCode::SUCCESS
        }),
        [flag, book, number] if flag == "--poem" => at_chapter(book, number, |c| {
            use bible_rs::poetry::Indentation;
            let trace = c.execute().trace;
            if trace.poem().is_empty() {
                eprintln!("No source line layout cataloged for {c}.");
                return ExitCode::FAILURE;
            }
            println!("{c}");
            for verse in trace.poem() {
                for (i, line) in verse.lines.iter().enumerate() {
                    if line.break_before {
                        println!();
                    }
                    let marker = if i == 0 {
                        format!("{}:{:02}", c.number, verse.number)
                    } else {
                        String::new()
                    };
                    let indent = match line.indentation {
                        Indentation::Main => "",
                        Indentation::Continuation => "  ",
                    };
                    println!("{marker:>6} {indent}{}", line.text);
                }
            }
            ExitCode::SUCCESS
        }),
        [flag, book, number] if flag == "--letter" => at_chapter(book, number, |c| {
            if let Some(letter) = c.execute().world.philemon.correspondence {
                println!("Philemon 1: {letter:#?}");
                ExitCode::SUCCESS
            } else {
                eprintln!("No structured letter has been reached at {c}.");
                ExitCode::FAILURE
            }
        }),
        [flag, book, number] if flag == "--references" => at_chapter(book, number, |c| {
            let trace = c.execute().trace;
            if trace.references().is_empty() {
                println!("No cross-references cataloged for {c}.");
            }
            for link in trace.references() {
                match link.source {
                    ReferenceSource::Matched { passage, context } => {
                        println!(
                            "{} -> {passage} ({:?}; source: {context:?})",
                            link.receiver, link.relation
                        );
                    }
                    ReferenceSource::UnresolvedProphets => {
                        println!(
                            "{} -> unspecified prophets ({:?})",
                            link.receiver, link.relation
                        );
                    }
                }
            }
            ExitCode::SUCCESS
        }),
        [flag, book, number, name] if flag == "--person" => {
            at_chapter(book, number, |c| person(&c.execute().world, name))
        }
        [flag, book, number, name] if flag == "--event" => {
            at_chapter(book, number, |c| event(&c.execute().world, name))
        }
        [book, number] => at_chapter(book, number, |c| {
            print!("{}", c.render());
            ExitCode::SUCCESS
        }),
        _ => {
            eprintln!("Usage: bible-rs --list | bible-rs <book> <chapter>");
            eprintln!(
                "       bible-rs --world|--passages|--poem|--letter|--references <book> <chapter>"
            );
            eprintln!("       bible-rs --person|--event <book> <chapter> <name>");
            ExitCode::from(2)
        }
    }
}
