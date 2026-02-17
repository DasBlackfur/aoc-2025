use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

#[aoc_generator(day2)]
pub fn input_generator(input: &str) -> Vec<(u64, u64)> {
    input.split(',').map(|range| {
        let mut iter = range.split('-');
        (iter.next().unwrap().parse::<u64>().unwrap(),
        iter.next().unwrap().parse::<u64>().unwrap())
    }).collect()
}

#[aoc(day2, part1)]
pub fn solve_part1(input: &[(u64, u64)]) -> u64 {
    input.iter().flat_map(|range| range.0..=range.1).filter(|num| {
        let num_string = num.to_string();
        if num_string.len() % 2 != 0 {
            return false;
        }

        let split_string = num_string.split_at(num_string.len() / 2);
        if split_string.0 == split_string.1 {
            return true;
        }
        false
    }).sum()
}

#[aoc(day2, part2)]
pub fn solve_part2(input: &[(u64, u64)]) -> u64 {
    input.iter().flat_map(|range| range.0..=range.1).filter(|num| {
        let num_string = num.to_string();
        (1..=(num_string.len() / 2)).any(|split| {
            let splits = num_string.chars().chunks(split);
            let first = splits.into_iter().next().unwrap().collect_vec();
            splits.into_iter().all(|part| part.collect_vec() == first)
        })
    }).sum()
}

#[cfg(test)]
mod tests {
    use crate::day02::{input_generator, solve_part1, solve_part2};

    #[test]
    fn task_sample() {
        let input = input_generator("11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124");
        assert_eq!(solve_part1(&input), 1227775554);
        assert_eq!(solve_part2(&input), 4174379265);
    }
}