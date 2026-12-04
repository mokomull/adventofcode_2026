use day_03::{INPUT, parse, part_1, part_2};

fn main() {
    let map = parse(INPUT);
    dbg!(part_1(&map));
    dbg!(part_2(&map));
}
