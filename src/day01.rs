use aoc_runner_derive::{aoc, aoc_generator};

#[aoc_generator(day1)]
pub fn input_generator(input: &str) -> Vec<i16> {
    input.lines().map(|line| {
        let sign = if line.starts_with('L') { -1 } else { 1 };

        line.split_at(1).1.parse::<i16>().unwrap() * sign
    }).collect()
}

#[aoc(day1, part1)]
pub fn solve_part1(input: &[i16]) -> u32 {
    let mut dial = 50;
    let mut count = 0;

    for turn in input {
        dial += turn;
        while dial < 0 {
            dial += 100;
            
        }
        dial %= 100;
        if dial == 0 {
            count += 1;
        }
    }

    count
}

#[aoc(day1, part2)]
pub fn solve_part2(input: &[i16]) -> u32 {
    let mut dial = 50;
    let mut count = 0;

    let stepped_input = input.iter().flat_map(|turn| {
        let dir = turn / turn.abs();
        let mut turns = Vec::new();
        for _ in 0..turn.abs() {
            turns.push(dir);
        }
        turns
    });

    for turn in stepped_input {
        dial += turn;
        while dial < 0 {
            dial += 100;
            
        }
        dial %= 100;
        if dial == 0 {
            count += 1;
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use crate::day01::{input_generator, solve_part1, solve_part2};

    #[test]
    fn task_sample() {
        let input = input_generator("L68
L30
R48
L5
R60
L55
L1
L99
R14
L82");
        assert_eq!(solve_part1(&input), 3);
        assert_eq!(solve_part2(&input), 6);
    }
}