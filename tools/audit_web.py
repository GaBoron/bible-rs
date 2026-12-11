#!/usr/bin/env python3
"""Compare the CLI's references and text to the pinned public-domain WEB archive.

A mismatch is a review lead, not a claim that a semantic paraphrase is wrong.
The ZIP is a developer input; running the Rust program never reads it.
"""

import argparse
import hashlib
from pathlib import Path
import re
import subprocess
import sys
import zipfile

ARCHIVE_SHA256 = "97241a139e4ef0f0e8e544b28eb56e2cf2f3ccfdb7f40856851eb333e5065c1a"


def read_chapters(raw):
    # Footnotes and cross-reference apparatus are not the spoken verse.
    text = re.sub(r"\\([fx]) .*?\\\1\*", "", raw, flags=re.S)
    text = text.replace(r"\+w", r"\w")
    text = re.sub(r"\\(?:qs|wj|nd|add)\*?", "", text)
    text = re.sub(r"\\bk\*? *", "", text)
    text = re.sub(r"\\w ([^|]+)\|[^\\]*\\w\*", r"\1", text)
    # Speakers are kept as CLI metadata; compare them with the verses.
    text = re.sub(
        r"^\\sp ([^\n]+)\n(?:\\q\d* *\n)*\\v (\d+) +",
        lambda m: f"\\v {m[2]} [{m[1].strip()}] ",
        text,
        flags=re.M,
    )
    text = re.sub(r"^\\sp ([^\n]+)$", lambda m: f"[{m[1].strip()}]", text, flags=re.M)
    for chapter in re.split(r"^\\c ", text, flags=re.M)[1:]:
        number = int(chapter.split()[0])
        pieces = re.split(r"^\\v (\d+) +", chapter, flags=re.M)[1:]
        verses = {}
        for verse, body in zip(pieces[::2], pieces[1::2], strict=True):
            body = re.sub(r"^\\(?:p|m|q\d*|pi\d*|li\d*|mi|nb|pc|pr|qr|qc)(?: +|$)", "", body, flags=re.M)
            body = re.sub(r"^\\(?:b|s\d*|r|d|cl)(?: [^\n]*)?$", "", body, flags=re.M)
            body = " ".join(body.split())
            if "\\" in body:
                raise ValueError(f"Unexpected USFM marker at {number}:{verse}: {body[:100]}")
            verses[int(verse)] = body or "[No verse text in this WEB edition.]"
        yield number, verses


def canonical_source(path):
    with zipfile.ZipFile(path) as archive:
        for name in sorted(archive.namelist()):
            match = re.fullmatch(r"(\d\d)-[A-Z0-9]{3}engwebp\.usfm", name)
            if not match:
                continue
            index = int(match[1])
            if not (2 <= index <= 40 or 70 <= index <= 96):
                continue
            raw = archive.read(name).decode("utf-8-sig")
            book = re.search(r"^\\h +([^\n]+)", raw, flags=re.M)[1].strip()
            yield book, dict(read_chapters(raw))


def cli_verses(binary, book, chapter, heading):
    output = subprocess.check_output([binary, book, str(chapter)], text=True).splitlines()
    if not output or output[0] != heading:
        raise ValueError(f"CLI header mismatch for {book} {chapter}")
    verses = {}
    last = None
    for line in output[1:]:
        match = re.fullmatch(rf"{chapter}:(\d+) (.*)", line)
        if match:
            last = int(match[1])
            if last in verses:
                raise ValueError(f"Duplicate CLI verse at {book} {chapter}:{last}")
            verses[last] = match[2]
        elif last is not None and line.startswith("     "):
            verses[last] += " " + line.strip()
        else:
            raise ValueError(f"Unrecognized CLI line at {book} {chapter}")
    return {verse: " ".join(line.split()) for verse, line in verses.items()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path, help="Pinned engwebp_usfm.zip")
    parser.add_argument("--binary", type=Path, default=Path("target/debug/bible-rs"))
    parser.add_argument("--details", action="store_true", help="Print references of text differences")
    parser.add_argument("--strict-text", action="store_true", help="Fail also on text differences")
    args = parser.parse_args()
    if hashlib.sha256(args.archive.read_bytes()).hexdigest() != ARCHIVE_SHA256:
        parser.error("WEB archive SHA-256 differs from the edition pinned for this audit")
    source = dict(canonical_source(args.archive))
    expected = [(book, ch) for book, chapters in source.items() for ch in chapters]
    if len(source) != 66 or len(expected) != 1189:
        parser.error("Archive did not contain the expected canon")

    binary = args.binary.resolve()
    headings = subprocess.check_output([binary, "--list"], text=True).splitlines()
    index = [line.split(" — ", 1)[0].rsplit(" ", 1) for line in headings]
    if [(book, int(ch)) for book, ch in index] != expected:
        parser.error("CLI canonical order or chapter coverage differs from the WEB archive")

    count = differences = structural = 0
    with_heading = dict(zip(expected, headings, strict=True))
    for book, chapters in source.items():
        book_diff = 0
        book_count = 0
        for n, want in chapters.items():
            got = cli_verses(binary, book, n, with_heading[book, n])
            if list(want) != list(got):
                structural += 1
                print(f"Verse order/coverage mismatch: {book} {n}", file=sys.stderr)
            for verse in sorted(want.keys() & got.keys()):
                if want[verse] != got[verse]:
                    book_diff += 1
                    if args.details:
                        print(f"Text differs: {book} {n}:{verse}")
            book_count += len(want)
        count += book_count
        differences += book_diff
        print(f"{book:<17} {len(chapters):>3} chapters | {book_count:>4} verses | {book_diff:>3} text differences")
    print(f"Total: {len(source)} books, {len(expected)} chapters, {count} verses; "
          f"{structural} structural mismatches, {differences} text differences.")
    return int(bool(structural or (args.strict_text and differences)))


if __name__ == "__main__":
    sys.exit(main())
