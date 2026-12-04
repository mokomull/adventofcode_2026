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
            for side_length in 1..=(size - std::cmp::max(i, j)) {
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

pub fn part_2(map: &BTreeSet<(usize, usize)>) -> u64 {
    let size = map.iter().flat_map(|&(i, j)| [i, j]).max().unwrap();

    map.iter()
        .map(|&(i, j)| {
            let mut count = 0;
            for other_i in (i + 1)..=size {
                for other_j in 0..=j {
                    // the "second" corner is *always* directly below or to the left of (i,j) so we
                    // don't double-count squares

                    // let the coordinates overflow naturally; large integers near 2^64 will simply
                    // not be in our map anyway because our map is not nearly that big.
                    let di = other_i - i;
                    // always going to be nonpositive.  one could flip the order of the arithmetic
                    // but it's less confusing to think of di and dj in the same direction.
                    let dj = other_j.wrapping_sub(j);

                    if [
                        (other_i, other_j),
                        (i.wrapping_sub(dj), j + di),
                        (other_i.wrapping_sub(dj), other_j + di),
                    ]
                    .into_iter()
                    .all(|other_corner| map.contains(&other_corner))
                    {
                        count += 1
                    }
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

    #[test]
    fn examples_part_2() {
        for map in [
            "#...#
.....
.....
.....
#...#
",
            ".#...
....#
.....
#....
...#.
",
            "..#..
.....
#...#
.....
..#..
",
            "....#..
.......
#......
.......
......#
.......
..#....
",
        ] {
            let map = parse(map);
            assert_eq!(part_2(&map), 1);
        }

        for map in [
            "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
        ] {
            let map = parse(map);
            assert_eq!(part_2(&map), 6);
        }

        {
            let map = parse(
                "#.###
.##.#
##.##
.#.#.
.##.#
",
            );
            assert_eq!(part_2(&map), 5);
        }

        {
            let map = parse(
                "#######
#######
#######
#######
#######
#######
#######
",
            );
            assert_eq!(part_2(&map), 196);
        }
    }

    #[test]
    fn input() {
        let map = parse(INPUT);
        assert_eq!(part_1(&map), 322);
        assert_eq!(part_2(&map), 1281);
    }
}
