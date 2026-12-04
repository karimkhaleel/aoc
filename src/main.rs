use chrono::{Datelike, Local};
use std::{env, error::Error, fs, path::Path};

const MANIFEST: &str = r#"[package]
name = "day-DAY"
version = "0.1.0"
edition = "2021"
"#;

const SOLUTION: &str = r#"pub fn part1(_input: &str) -> String {
    todo!()
}

pub fn part2(_input: &str) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "fill example.txt and the expected answer"]
    fn part1_example() {
        assert_eq!(part1(include_str!("../example.txt")), "");
    }

    #[test]
    #[ignore = "fill in the expected answer"]
    fn part1_real() {
        assert_eq!(part1(include_str!("../input.txt")), "");
    }

    #[test]
    #[ignore = "fill example.txt and the expected answer"]
    fn part2_example() {
        assert_eq!(part2(include_str!("../example.txt")), "");
    }

    #[test]
    #[ignore = "fill in the expected answer"]
    fn part2_real() {
        assert_eq!(part2(include_str!("../input.txt")), "");
    }
}
"#;

fn parse_day(arg: Option<String>) -> Result<u8, &'static str> {
    let day = arg.ok_or("usage: cargo run -- <day 1-25>")?;
    match day.parse::<u8>() {
        Ok(day @ 1..=25) => Ok(day),
        _ => Err("day must be a number from 1 to 25"),
    }
}

fn is_puzzle_input(content_type: &str, input: &str) -> bool {
    content_type.starts_with("text/plain") && !input.is_empty()
}

fn write_day(path: &Path, day: u8, input: &str) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(path.join("src"))?;
    fs::write(
        path.join("Cargo.toml"),
        MANIFEST.replace("DAY", &day.to_string()),
    )?;
    fs::write(path.join("src/lib.rs"), SOLUTION)?;
    fs::write(path.join("example.txt"), "")?;
    fs::write(path.join("input.txt"), input)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let day = parse_day(args.next())?;
    if args.next().is_some() {
        return Err("usage: cargo run -- <day 1-25>".into());
    }
    let year = Local::now().year();
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(year.to_string())
        .join(day.to_string());
    if path.exists() {
        return Err(format!(
            "{} already exists; refusing to overwrite it",
            path.display()
        )
        .into());
    }

    let token = env::var("AOC_SESSION")
        .map_err(|_| "set AOC_SESSION to your Advent of Code session token")?;
    if token.trim().is_empty() {
        return Err("AOC_SESSION is empty".into());
    }
    let response = ureq::get(&format!("https://adventofcode.com/{year}/day/{day}/input"))
        .set("Cookie", &format!("session={token}"))
        .set(
            "User-Agent",
            "aoc-bootstrap/0.1 (personal puzzle input downloader)",
        )
        .call()?;
    let content_type = response.header("Content-Type").unwrap_or("").to_owned();
    let input = response.into_string()?;
    if !is_puzzle_input(&content_type, &input) {
        return Err("received an empty or non-text response instead of puzzle input".into());
    }

    write_day(&path, day, &input)?;
    println!(
        "Created {}. Fill example.txt and expected answers, then enable the tests.",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_only_advent_days() {
        assert_eq!(parse_day(Some("1".into())).unwrap(), 1);
        assert_eq!(parse_day(Some("25".into())).unwrap(), 25);
        for invalid in [
            None,
            Some("0".into()),
            Some("26".into()),
            Some("../1".into()),
        ] {
            assert!(parse_day(invalid).is_err());
        }
    }

    #[test]
    fn accepts_plain_text_even_when_it_starts_with_html_like_characters() {
        assert!(is_puzzle_input("text/plain; charset=utf-8", "<>\n"));
        assert!(!is_puzzle_input("text/html", "<html>log in</html>"));
        assert!(!is_puzzle_input("text/plain", ""));
    }

    #[test]
    fn creates_separate_input_and_four_ignored_tests() {
        let path = env::temp_dir().join(format!("aoc-bootstrap-{}", std::process::id()));
        let day = path.join("1");
        write_day(&day, 1, "real input\n").unwrap();
        assert_eq!(
            fs::read_to_string(day.join("input.txt")).unwrap(),
            "real input\n"
        );
        assert_eq!(fs::read_to_string(day.join("example.txt")).unwrap(), "");
        assert!(fs::read_to_string(day.join("Cargo.toml"))
            .unwrap()
            .contains("name = \"day-1\""));
        assert_eq!(
            fs::read_to_string(day.join("src/lib.rs"))
                .unwrap()
                .matches("#[ignore")
                .count(),
            4
        );
        fs::remove_dir_all(path).unwrap();
    }
}
