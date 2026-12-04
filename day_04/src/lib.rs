use std::num::NonZeroU8;

pub static INPUT: &str = include_str!("input.txt");

fn shortest_instruction(barcode: &str) -> u64 {
    'mismatch: for length in 1..=barcode.len() {
        for i in 0..length {
            let mut color: Option<NonZeroU8> = None;

            for c in barcode.bytes().skip(i).step_by(length) {
                let c = NonZeroU8::try_from(c).expect("null byte observed");

                match color {
                    _ if u8::from(c) == b'?' => (), // anything matches against a ?
                    Some(already_chosen) if already_chosen != c => {
                        continue 'mismatch;
                    }
                    Some(_) => (), // matches existing choice for color in the ith position
                    None => {
                        // ossify the choice of color
                        color = Some(c);
                    }
                }
            }
        }

        return length as u64;
    }

    unreachable!()
}

pub fn part_1(input: &str) -> u64 {
    input.lines().map(|l| shortest_instruction(l.trim())).sum()
}

pub fn part_2(input: &str) -> u64 {
    let concatenated = input.lines().map(|l| l.trim()).collect::<String>();
    shortest_instruction(&concatenated)
}

#[cfg(test)]
mod test {
    use crate::{INPUT, part_1, part_2, shortest_instruction};

    #[test]
    fn examples() {
        assert_eq!(shortest_instruction("rgbrgbrgbr"), 3);
        assert_eq!(shortest_instruction("?rv"), 2);
        assert_eq!(shortest_instruction("o??v???y"), 5);
        assert_eq!(shortest_instruction("??bg?v??"), 4);
        assert_eq!(shortest_instruction("??b?????"), 1);

        assert_eq!(
            shortest_instruction(
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            ),
            16
        );
    }

    #[test]
    fn failure() {
        assert_eq!(shortest_instruction("gyg?r??o"), 8);
    }

    #[test]
    fn input() {
        assert_eq!(part_1(INPUT), 8142);
        assert_eq!(part_2(INPUT), 1799);
    }
}
