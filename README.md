# Advent of Code

Enter the development shell with `nix develop` (opens zsh). Set your Advent of
Code session cookie value in `AOC_SESSION`, then run:

```sh
cargo run -- 4
```

This creates `CURRENT_YEAR/4/` with a Rust crate, downloaded `input.txt`, and an
empty `example.txt`. Paste the puzzle example into `example.txt`, implement
`part1` and `part2` in `src/lib.rs`, fill in the expected answers, and remove
`#[ignore]` from tests as you solve them. Run `cargo test` from that day's
directory. Downloaded inputs are ignored by Git.
