//! Compare the public CLI with the pinned public-domain WEB archive.
//! Text differences are review leads, not proof that an adaptation is wrong.
use regex::{Captures, Regex};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use zip::ZipArchive;

const ARCHIVE_SHA256: &str = "97241a139e4ef0f0e8e544b28eb56e2cf2f3ccfdb7f40856851eb333e5065c1a";
type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Verses = Vec<(u16, String)>;
type Chapters = Vec<(u16, Verses)>;
type Canon = Vec<(String, Chapters)>;

fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn newlines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn read_chapters(raw: &str) -> Result<Chapters> {
    // Rust regex has no backreferences. Remove the two USFM apparatus types
    // separately; neither is part of the spoken verse.
    let mut text = raw.to_owned();
    for pattern in [
        r"(?s)\\f .*?\\f\*",
        r"(?s)\\x .*?\\x\*",
        r"\\(?:qs|wj|nd|add)\*?",
        r"\\bk\*? *",
    ] {
        text = Regex::new(pattern)?.replace_all(&text, "").into_owned();
    }
    text = text.replace(r"\+w", r"\w");
    text = Regex::new(r"\\w ([^|]+)\|[^\\]*\\w\*")?
        .replace_all(&text, "$1")
        .into_owned();
    text = Regex::new(r"(?m)^\\sp ([^\n]+)\n(?:\\q\d* *\n)*\\v (\d+) +")?
        .replace_all(&text, |c: &Captures<'_>| {
            format!(r"\v {} [{}] ", &c[2], c[1].trim())
        })
        .into_owned();
    text = Regex::new(r"(?m)^\\sp ([^\n]+)$")?
        .replace_all(&text, |c: &Captures<'_>| format!("[{}]", c[1].trim()))
        .into_owned();

    let chapter_marker = Regex::new(r"(?m)^\\c ")?;
    let verse_marker = Regex::new(r"(?m)^\\v (\d+) +")?;
    let paragraphs = Regex::new(r"(?m)^\\(?:p|m|q\d*|pi\d*|li\d*|mi|nb|pc|pr|qr|qc)(?: +|$)")?;
    let headings = Regex::new(r"(?m)^\\(?:b|s\d*|r|d|cl)(?: [^\n]*)?$")?;
    let mut chapters = Vec::new();
    for chapter in chapter_marker.split(&text).skip(1) {
        let number: u16 = chapter
            .split_whitespace()
            .next()
            .ok_or("Missing USFM chapter number")?
            .parse()?;
        let mut markers = verse_marker.captures_iter(chapter).peekable();
        let mut verses = Vec::new();
        while let Some(marker) = markers.next() {
            let verse: u16 = marker[1].parse()?;
            let start = marker.get(0).unwrap().end();
            let end = markers
                .peek()
                .map_or(chapter.len(), |next| next.get(0).unwrap().start());
            let body = paragraphs.replace_all(&chapter[start..end], "");
            let body = headings.replace_all(&body, "");
            let body = normalize(&body);
            if body.contains('\\') {
                let preview: String = body.chars().take(100).collect();
                return Err(
                    format!("Unexpected USFM marker at {number}:{verse}: {preview}").into(),
                );
            }
            if verses.iter().any(|(existing, _)| *existing == verse) {
                return Err(format!("Duplicate USFM verse at {number}:{verse}").into());
            }
            let body = if body.is_empty() {
                "[No verse text in this WEB edition.]".to_owned()
            } else {
                body
            };
            verses.push((verse, body));
        }
        chapters.push((number, verses));
    }
    Ok(chapters)
}

fn canonical_source(path: &Path) -> Result<Canon> {
    let bytes = fs::read(path)?;
    if format!("{:x}", Sha256::digest(&bytes)) != ARCHIVE_SHA256 {
        return Err("WEB archive SHA-256 differs from the edition pinned for this audit".into());
    }
    let mut archive = ZipArchive::new(Cursor::new(bytes))?;
    let filename = Regex::new(r"^(\d\d)-[A-Z0-9]{3}engwebp\.usfm$")?;
    let header = Regex::new(r"(?m)^\\h +([^\n]+)")?;
    let mut entries: Vec<_> = archive.file_names().map(str::to_owned).collect();
    entries.sort();
    let mut books = Vec::new();
    for name in entries {
        let Some(captures) = filename.captures(&name) else {
            continue;
        };
        let index: u8 = captures[1].parse()?;
        if !(2..=40).contains(&index) && !(70..=96).contains(&index) {
            continue;
        }
        let mut raw = String::new();
        archive.by_name(&name)?.read_to_string(&mut raw)?;
        let raw = newlines(raw.trim_start_matches('\u{feff}'));
        let book = header
            .captures(&raw)
            .ok_or_else(|| format!("Missing USFM book heading in {name}"))?[1]
            .trim()
            .to_owned();
        books.push((book, read_chapters(&raw)?));
    }
    Ok(books)
}

fn cli(binary: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new(binary).args(args).output()?;
    if !output.status.success() {
        return Err(format!(
            "CLI exited with {} for {:?}: {}",
            output.status,
            args,
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(newlines(&String::from_utf8(output.stdout)?))
}

fn cli_verses(binary: &Path, book: &str, chapter: u16, heading: &str) -> Result<Verses> {
    let number = chapter.to_string();
    let output = cli(binary, &[book, &number])?;
    let mut lines = output.lines();
    if lines.next() != Some(heading) {
        return Err(format!("CLI header mismatch for {book} {chapter}").into());
    }
    let prefix = format!("{chapter}:");
    let mut verses: Verses = Vec::new();
    for line in lines {
        if let Some((verse, body)) = line
            .strip_prefix(&prefix)
            .and_then(|rest| rest.split_once(' '))
            .filter(|(verse, _)| !verse.is_empty() && verse.bytes().all(|b| b.is_ascii_digit()))
        {
            let verse: u16 = verse.parse()?;
            if verses.iter().any(|(existing, _)| *existing == verse) {
                return Err(format!("Duplicate CLI verse at {book} {chapter}:{verse}").into());
            }
            verses.push((verse, body.to_owned()));
        } else if let Some((_, body)) = verses.last_mut().filter(|_| line.starts_with("     ")) {
            body.push(' ');
            body.push_str(line.trim());
        } else {
            return Err(format!("Unrecognized CLI line at {book} {chapter}").into());
        }
    }
    for (_, body) in &mut verses {
        *body = normalize(body);
    }
    Ok(verses)
}

struct Options {
    archive: PathBuf,
    binary: PathBuf,
    details: bool,
    strict_text: bool,
}

fn usage() {
    println!(
        "Usage: bible-audit-web <archive> [--binary <path>] [--details] [--strict-text]\n\
         Compare the CLI against the pinned engwebp_usfm.zip.\n\
         --details      Print references of text differences\n\
         --strict-text  Fail also on text differences"
    );
}

fn options() -> Result<Option<Options>> {
    let mut args = std::env::args_os().skip(1);
    let mut archive = None;
    let mut binary = PathBuf::from(format!(
        "target/debug/bible-rs{}",
        std::env::consts::EXE_SUFFIX
    ));
    let mut details = false;
    let mut strict_text = false;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--help" | "-h") => {
                usage();
                return Ok(None);
            }
            Some("--binary") => binary = args.next().ok_or("--binary needs a path")?.into(),
            Some("--details") => details = true,
            Some("--strict-text") => strict_text = true,
            Some(flag) if flag.starts_with('-') => {
                return Err(format!("Unknown option: {flag}").into());
            }
            _ if archive.is_none() => archive = Some(PathBuf::from(arg)),
            _ => return Err("Expected a single WEB archive path".into()),
        }
    }
    Ok(Some(Options {
        archive: archive.ok_or("Missing pinned WEB archive path")?,
        binary,
        details,
        strict_text,
    }))
}

fn audit(args: Options) -> Result<bool> {
    let source = canonical_source(&args.archive)?;
    let expected: Vec<_> = source
        .iter()
        .flat_map(|(book, chapters)| chapters.iter().map(move |(n, _)| (book.as_str(), *n)))
        .collect();
    if source.len() != 66 || expected.len() != 1189 {
        return Err("Archive did not contain the expected canon".into());
    }
    let binary = args.binary.canonicalize()?;
    let output = cli(&binary, &["--list"])?;
    let headings: Vec<_> = output.lines().collect();
    let index = headings
        .iter()
        .map(|line| {
            let (reference, _) = line.split_once(" — ").ok_or("Invalid CLI heading")?;
            let (book, n) = reference.rsplit_once(' ').ok_or("Invalid CLI reference")?;
            Ok((book, n.parse::<u16>()?))
        })
        .collect::<Result<Vec<_>>>()?;
    if index != expected {
        return Err("CLI canonical order or chapter coverage differs from the WEB archive".into());
    }
    let mut count = 0;
    let mut differences = 0;
    let mut structural = 0;
    let mut headings = headings.into_iter();
    for (book, chapters) in &source {
        let mut book_diff = 0;
        let mut book_count = 0;
        for (n, want) in chapters {
            let got = cli_verses(&binary, book, *n, headings.next().unwrap())?;
            if !want.iter().map(|(v, _)| v).eq(got.iter().map(|(v, _)| v)) {
                structural += 1;
                eprintln!("Verse order/coverage mismatch: {book} {n}");
            }
            let got: BTreeMap<_, _> = got.iter().map(|(v, text)| (*v, text)).collect();
            let want_sorted: BTreeMap<_, _> = want.iter().map(|(v, text)| (*v, text)).collect();
            for (verse, text) in want_sorted {
                if got.get(&verse).is_some_and(|actual| *actual != text) {
                    book_diff += 1;
                    if args.details {
                        println!("Text differs: {book} {n}:{verse}");
                    }
                }
            }
            book_count += want.len();
        }
        count += book_count;
        differences += book_diff;
        println!(
            "{book:<17} {:>3} chapters | {book_count:>4} verses | {book_diff:>3} text differences",
            chapters.len()
        );
    }
    println!(
        "Total: {} books, {} chapters, {count} verses; {structural} structural mismatches, \
         {differences} text differences.",
        source.len(),
        expected.len()
    );
    Ok(structural != 0 || (args.strict_text && differences != 0))
}

fn main() -> ExitCode {
    match options() {
        Ok(None) => ExitCode::SUCCESS,
        Ok(Some(args)) => match audit(args) {
            Ok(false) => ExitCode::SUCCESS,
            Ok(true) => ExitCode::FAILURE,
            Err(error) => {
                eprintln!("Audit error: {error}");
                ExitCode::from(2)
            }
        },
        Err(error) => {
            eprintln!("{error}");
            usage();
            ExitCode::from(2)
        }
    }
}
