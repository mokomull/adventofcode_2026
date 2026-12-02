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
}
