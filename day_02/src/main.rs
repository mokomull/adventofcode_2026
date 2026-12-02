use std::collections::HashMap;

static INPUT: &str = include_str!("input.txt");

fn parse(input: &str) -> Vec<u8> {
    input
        .trim()
        .bytes()
        .map(|b| {
            b"roygbv"
                .iter()
                .position(|&x| x == b)
                .expect("you can only type characters in [roygbv]") as u8
        })
        .collect()
}

fn main() {
    let input = parse(INPUT);

    dbg!(part_1(&input));
    dbg!(part_2(&input));
}

#[derive(Default)]
struct Robot(u64);

impl Robot {
    fn go_to_next(&mut self, target_color: u64) {
        let color = self.0 % 6;

        // go to the target color in the current run of "roygbv"
        self.0 += target_color - color;

        // and if we had already been on or past that color, then move forward to the next run
        if color >= target_color {
            self.0 += 6;
        }
    }
}

fn part_1(input: &[u8]) -> u64 {
    let mut robot = Robot::default();

    for &i in input {
        robot.go_to_next(i as u64);
    }

    robot.0
}

fn part_2(input: &[u8]) -> u64 {
    let mut counts: HashMap<u8, usize> = HashMap::new();

    for &i in input {
        *counts.entry(i).or_default() += 1;
    }

    let mut robot = Robot::default();

    while !counts.is_empty() {
        let this_color = robot.0 % 6;

        // going to the same color is always going to be the furthes
        let mut try_color = this_color;

        loop {
            let Some(count) = counts.remove(&(try_color as u8)) else {
                // but if we've used all the instructions pointing us to the furthest-away color,
                // then try the color one-step-less-far
                if try_color == 0 {
                    try_color += 5;
                } else {
                    try_color -= 1;
                };

                assert_ne!(
                    this_color, try_color,
                    "we should never need to try the original color again"
                );
                continue;
            };

            robot.go_to_next(try_color);

            if count > 1 {
                counts.insert(try_color as u8, count - 1);
            }

            break;
        }
    }

    robot.0
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part_1(&[0, 1, 2, 3, 4, 5]), 11);

        assert_eq!(part_2(&[0, 5, 5, 5, 4, 3]), 33);
    }

    #[test]
    fn input() {
        let input = parse(INPUT);
        assert_eq!(part_1(&input), 3716);
        assert_eq!(part_2(&input), 6217);
    }
}
