use std::collections::BTreeSet;

pub static INPUT: &str = include_str!("input.txt");

pub fn parse(input: &str) -> BTreeSet<(usize, usize)> {
    input
        .lines()
        .enumerate()
        .flat_map(|(i, line)| {
            line.bytes().enumerate().filter_map(
                move |(j, c)| {
                    if c == b'#' { Some((i, j)) } else { None }
                },
            )
        })
        .collect()
}

pub fn part_1(map: &BTreeSet<(usize, usize)>) -> u64 {
    let size = map.iter().flat_map(|&(i, j)| [i, j]).max().unwrap();

    map.iter()
        .map(|&(i, j)| {
            let mut count = 0;
            for side_length in 1..(size - std::cmp::max(i, j)) {
                if [
                    (i + side_length, j),
                    (i, j + side_length),
                    (i + side_length, j + side_length),
                ]
                .into_iter()
                .all(|other_corner| map.contains(&other_corner))
                {
                    count += 1
                }
            }
            count
        })
        .sum()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn examples() {
        for map in [
            "#...#
    .....
    .....
    .....
    #...#
    ",
            ".#..#
    .....
    .....
    .#..#
    .....
    ",
            ".....
    .....
    .##..
    .##..
    .....
    ",
            "#.###
    .##.#
    ##.##
    .#.#.
    .##.#
    ",
        ] {
            let map = parse(map);
            assert_eq!(part_1(&map), 1);
        }
        for map in [
            "#..#
.##.
.##.
#..#
",
            "#...#
.....
..#.#
.....
#.#.#
",
            "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
",
            ".##..
.##.#
.....
#.##.
..##.
",
        ] {
            let map = parse(map);
            assert_eq!(part_1(&map), 2);
        }

        {
            let map = parse(
                "#.#.#
.....
#.#.#
.....
#.#.#
",
            );
            assert_eq!(part_1(&map), 5);
        }

        {
            let map = parse(
                "#####
#####
#####
#####
#####
",
            );
            assert_eq!(part_1(&map), 30);
        }
    }
}
