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

fn part_1(input: &[u8]) -> u64 {
    let mut pos = 0;

    for &i in input {
        let i = i as u64;

        let color = pos % 6;
        if color < i {
            pos += i - color;
        } else {
            pos += 6 - color + i;
        }
    }

    pos
}

fn part_2(input: &[u8]) -> u64 {
    let mut counts: HashMap<u8, usize> = HashMap::new();

    for &i in input {
        *counts.entry(i).or_default() += 1;
    }

    let mut pos = 0;

    while !counts.is_empty() {
        let this_color = pos % 6;

        let mut try_color = this_color;

        loop {
            let Some(count) = counts.remove(&(try_color as u8)) else {
                // try the color one-step-less-far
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

            if this_color < try_color {
                pos += try_color - this_color;
            } else {
                pos += 6 - this_color + try_color;
            }

            if count > 1 {
                counts.insert(try_color as u8, count - 1);
            }

            break;
        }
    }

    pos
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
