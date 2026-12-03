use std::fs::read_to_string;

fn buh (c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("BAD INPUT: {c}"),
    }
}
fn char_distance(last: char, current: char) -> i32 {
    (buh(current) - buh(last)) % 6 + 6
}
fn fchar_distance(last: char, current: char) -> i32 {
    match (last, current) {
        ('r', 'r') => 6,
        ('r', 'o') => 1,
        (a, b) => panic!("Bad a/b: {a}/{b}")
    }
}
fn part_1(input: &str) -> i32 {
    let mut last = 'r';
    let mut distance = 0;
    for char in input.chars() {
        let step = char_distance(last, char);
        distance += step;
        println!("last: {last}, char: {char}, step: {step}, distance: {distance}");
        last = char;
    }
    distance
}

fn main() {
    let text_file_string = read_to_string("./day_01/input.txt").expect("It was supposed to work");
    let sample_input = text_file_string.trim();
    let part_1_result = part_1(sample_input);
    println!("WHAT IS part_1_result?? {part_1_result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_test() {
        assert_eq!(part_1("o"), 1);
        assert_eq!(part_1("ob"), 4);
        assert_eq!(part_1("obb"), 4);
        assert_eq!(part_1("obbvb"), 16);
        assert_eq!(part_1("roygbv"), 11);
        assert_eq!(part_1("vbgyor"), 30);
        assert_eq!(part_1("vvvvvv"), 35);
    }

}
