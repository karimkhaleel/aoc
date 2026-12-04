use itertools::Itertools;
use rustc_hash::FxHashMap;

pub fn part1(_input: &str) -> String {
    _input
        .lines()
        .fold(FxHashMap::default(), |mut m, x| {
            *m.entry(x).or_insert(0) += 1;
            m
        })
        .into_iter()
        .k_largest_by_key(3, |&(_, c)| c)
        .map(|(value, _)| value.parse::<u64>().unwrap())
        .product::<u64>()
        .to_string()
}

pub fn part2(_input: &str) -> String {
    _input
        .lines()
        .fold(FxHashMap::default(), |mut m, x| {
            *m.entry(x).or_insert(0) += 1;
            m
        })
        .into_iter()
        .k_smallest_by_key(3, |&(_, c)| c)
        .map(|(value, _)| value.parse::<u64>().unwrap())
        .product::<u64>()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(include_str!("../example.txt")), "186276");
    }

    #[test]
    fn part1_real() {
        #[ignore = "fill in the expected answer"]
        assert_eq!(part1(include_str!("../input.txt")), "99912526");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(include_str!("../example.txt")), "193050");
    }

    #[test]
    fn part2_real() {
        assert_eq!(part2(include_str!("../input.txt")), "544753692");
    }
}
