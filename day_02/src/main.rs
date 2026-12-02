static INPUT: &str = include_str!("input.txt");

fn main() {
    let input: Vec<u8> = INPUT
        .trim()
        .bytes()
        .map(|b| {
            b"roygbv"
                .iter()
                .position(|&x| x == b)
                .expect("you can only type characters in [roygbv]") as u8
        })
        .collect();

    dbg!(part_1(&input));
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

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part_1(&[0, 1, 2, 3, 4, 5]), 11);
    }
}
