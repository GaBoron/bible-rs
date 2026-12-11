use bible_rs::{CHAPTERS, chapter};
use std::{env, process::ExitCode};

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [flag] if flag == "--list" => {
            for chapter in CHAPTERS {
                println!("{chapter}");
            }
            ExitCode::SUCCESS
        }
        [book, number] => {
            if let Some(chapter) = number.parse().ok().and_then(|number| chapter(book, number)) {
                print!("{}", chapter.render());
                ExitCode::SUCCESS
            } else {
                eprintln!("Chapter not implemented; use --list.");
                ExitCode::FAILURE
            }
        }
        _ => {
            eprintln!("Usage: bible-rs --list | bible-rs <book> <chapter>");
            ExitCode::from(2)
        }
    }
}
