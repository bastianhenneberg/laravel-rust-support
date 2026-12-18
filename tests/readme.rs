//! The README's examples run as doctests; the German README shows the same code, with its comments translated.

/// The code of every `rust` block in a README, without its comments.
fn examples(readme: &str) -> Vec<String> {
    let mut examples = Vec::new();
    let mut example: Option<String> = None;
    for line in readme.lines() {
        match &mut example {
            None if line.starts_with("```rust") => example = Some(String::new()),
            Some(code) if line == "```" => {
                examples.push(std::mem::take(code));
                example = None;
            }
            Some(code) => {
                let comment = line
                    .match_indices("//")
                    .find(|(at, _)| *at == 0 || line[..*at].ends_with(char::is_whitespace));
                code.push_str(comment.map_or(line, |(at, _)| &line[..at]).trim_end());
                code.push('\n');
            }
            None => {}
        }
    }

    examples
}

#[test]
fn the_german_readme_shows_the_same_code() {
    let english = examples(include_str!("../README.md"));

    assert_ne!(english, Vec::<String>::new(), "the README shows no Rust example");
    assert_eq!(examples(include_str!("../README.de.md")), english);
}
