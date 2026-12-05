use std::fs::read_to_string;

fn part_1(input: &str) -> i32 {
    let mut count = 0;
    let lines = input.split("\n");
    for line in lines.into_iter() {
        let line_chars = line.chars();
        let length = line_chars.clone().count();
        // at a maximum, only need to solve for the last character before the last question mark
        // input ??bg?v?? only solve for ??bg?v
        // input ??b????? only solve for ??b
        let mut length_to_solve = 0;
        let mut buh: Vec<char> = vec![];
        for (i, char) in line_chars.enumerate() {
            buh.append(char);
            match char {
                '?' => length_to_solve += 1,
                _ => buh.append(),
            }
        }
    }
    count
}

fn main() {
    let text_file_string = read_to_string("./day_04/input.txt").expect("It was supposed to work");
    let sample_input = text_file_string.trim();
    let part_1_result = part_1(sample_input);
    println!("WHAT IS part_1_result?? {part_1_result}");
    // WHAT IS part_1_result?? 312
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_test_a() {assert_eq!(part_1("rgbrgbrgbr"), 3)}

    #[test]
    fn part_1_test_b() {assert_eq!(part_1("?rv"), 2)}

    #[test]
    fn part_1_test_c() {assert_eq!(part_1("o??v???y"), 5)}

    #[test]
    fn part_1_test_d() {assert_eq!(part_1("??bg?v??"), 4)}

    #[test]
    fn part_1_test_e() {assert_eq!(part_1("??b?????"), 1)}

    #[test]
    fn part_1_test_f() {assert_eq!(part_1("???"), 1)}

    #[test]
    fn part_1_test_all_together_now() {assert_eq!(part_1("
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
".trim()), 3 + 2 + 5 + 4 + 1 + 1)}

}
