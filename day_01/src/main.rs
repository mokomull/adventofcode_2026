use std::collections::HashMap;

static INPUT: &str = include_str!("input.txt");

fn main() {
    let input: Vec<u64> = INPUT.lines().map(|l| l.trim().parse().unwrap()).collect();

    dbg!(part_1(&input));
    dbg!(part_2(&input));
}

fn do_part<T>(input: &[u64], sort_key: impl Fn(&(usize, u64)) -> T) -> u64
where
    T: Ord,
{
    let mut counts = HashMap::new();

    for &i in input {
        *counts.entry(i).or_default() += 1
    }

    let mut by_count: Vec<(usize, u64)> = counts.into_iter().map(|(i, count)| (count, i)).collect();
    by_count.sort_unstable_by_key(sort_key);

    by_count[0].1 * by_count[1].1 * by_count[2].1
}

fn part_1(input: &[u64]) -> u64 {
    do_part(input, |(count, _i)| std::cmp::Reverse(*count))
}

fn part_2(input: &[u64]) -> u64 {
    do_part(input, |(count, _i)| *count)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn input() {
        let input: Vec<u64> = INPUT.lines().map(|l| l.trim().parse().unwrap()).collect();
        assert_eq!(part_1(&input), 225441216);
        assert_eq!(part_2(&input), 62025920);
    }
}
