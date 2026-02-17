use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools as _;

#[aoc_generator(day3)]
pub fn input_generator(input: &str) -> Vec<Vec<u8>> {
    input.lines().map(|line| line.chars().map(|char| char.to_digit(10).unwrap() as u8).collect()).collect()
}

#[aoc(day3, part1)]
pub fn solve_part1(input: &[Vec<u8>]) -> u32 {
    input.iter().map(|bank| {
        let (_, search) = bank.split_last().unwrap();

        let pos = search.iter().position_max().unwrap();
        let fst_dig = bank[pos] as u32;
        let sec_dig = (*bank[pos+1..].iter().max().unwrap()) as u32;

        let num = fst_dig * 10 + sec_dig;
        println!("{num}");
        num
    }).sum()
}

#[aoc(day3, part2)]
pub fn solve_part2(input: &[Vec<u8>]) -> u32 {
    0
}

#[cfg(test)]
mod tests {
    use crate::day03::{input_generator, solve_part1, solve_part2};

    #[test]
    fn task_sample() {
        let input = input_generator("987654321111111
811111111111119
234234234234278
818181911112111");
        assert_eq!(solve_part1(&input), 357);
        assert_eq!(solve_part2(&input), 0);
    }
}