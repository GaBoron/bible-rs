use bible_rs::CHAPTERS;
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
            let number = number.parse::<u16>().ok();
            if let Some(chapter) = CHAPTERS
                .iter()
                .find(|c| c.book.eq_ignore_ascii_case(book) && Some(c.number) == number)
            {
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
