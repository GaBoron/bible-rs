use bible_rs::CHAPTERS;
#[test]
fn the_laments_do_not_enact_another_fall_of_jerusalem() {
    let a = CHAPTERS
        .iter()
        .find(|c| c.book == "Jeremiah" && c.number == 52)
        .unwrap()
        .execute();
    let b = CHAPTERS
        .iter()
        .find(|c| c.book == "Lamentations" && c.number == 5)
        .unwrap()
        .execute();
    assert_eq!(a.world, b.world);
    assert!(b.world.nehemiah.wall_dedicated);
}

#[test]
fn the_five_laments_preserve_verse_output_and_english_poetic_lines() {
    use bible_rs::{chapter, poetry::Indentation};
    let expected = [108, 101, 127, 80, 44];
    for (i, expected) in expected.into_iter().enumerate() {
        let trace = chapter("Lamentations", i as u16 + 1)
            .unwrap()
            .execute()
            .trace;
        assert_eq!(
            trace
                .poem()
                .iter()
                .map(|verse| verse.lines.len())
                .sum::<usize>(),
            expected
        );
        assert_eq!(trace.poem().len(), trace.entries().len());
        for (poem, verse) in trace.poem().iter().zip(trace.entries()) {
            assert_eq!(poem.number, verse.verse);
            assert_eq!(
                poem.lines
                    .iter()
                    .map(|line| line.text)
                    .collect::<Vec<_>>()
                    .join(" "),
                verse.line
            );
        }
    }
    let trace = chapter("Lamentations", 1).unwrap().execute().trace;
    let first = trace.poem()[0];
    assert_eq!(
        first.line_groups().map(<[_]>::len).collect::<Vec<_>>(),
        vec![2, 2, 2]
    );
    assert_eq!(first.lines[1].indentation, Indentation::Continuation);
    assert!(trace.poem()[1].lines[0].break_before);

    let bin = env!("CARGO_BIN_EXE_bible-rs");
    let cli = std::process::Command::new(bin)
        .args(["--poem", "Lamentations", "1"])
        .output()
        .unwrap();
    assert!(cli.status.success());
    let text = String::from_utf8(cli.stdout).unwrap();
    assert!(text.contains("  1:01 How the city sits solitary,\n         that was full of people!"));
}
