static INPUT: &str = include_str!("input.txt");

fn shortest_instruction(barcode: &str) -> u64 {
    0
}

#[cfg(test)]
mod test {
    use crate::shortest_instruction;

    #[test]
    fn examples() {
        assert_eq!(shortest_instruction("rgbrgbrgbr"), 3);
        assert_eq!(shortest_instruction("?rv"), 2);
        assert_eq!(shortest_instruction("o??v???y"), 5);
        assert_eq!(shortest_instruction("??bg?v??"), 4);
        assert_eq!(shortest_instruction("??b?????"), 1);
    }
}
