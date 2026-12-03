use std::fs::read_to_string;
use std::str::Split;

fn is_tree_at_coord (lines: &Split<&str>, (x, y): (usize, usize)) -> bool {
    let line = match lines.clone().skip(y).next() {
        Some(line) => line,
        _ => return false
    };
    let char = match line.chars().skip(x).next()  {
        Some(char) => char,
        _ => return false
    };
    char == '#'
}

fn part_1(input: &str) -> i32 {
    let mut count = 0;
    let lines = input.split("\n");
    for (y1, line) in lines.clone().enumerate() {
        let line_chars = line.chars();
        for (x1, char) in line_chars.enumerate() {
            if char == '#' {
                let offset = x1 + 1;
                for (i, char) in line.chars().skip(offset).enumerate() {
                    let x2 = offset + i;
                    if char == '#' {
                        let distance = x2 - x1;
                        let y2 = y1 + distance;
                        let br = (x2, y2);
                        if !is_tree_at_coord(&lines, br) {
                            continue;
                        }
                        let bl = (x1, y2);
                        if !is_tree_at_coord(&lines, bl) {
                            continue;
                        }
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn main() {
    let text_file_string = read_to_string("./day_03/input.txt").expect("It was supposed to work");
    let sample_input = text_file_string.trim();
    let part_1_result = part_1(sample_input);
    println!("WHAT IS part_1_result?? {part_1_result}");
    // WHAT IS part_1_result?? 312
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_test_a() {
        assert_eq!(part_1("
#...#
.....
.....
.....
#...#
".trim()), 1);
        assert_eq!(part_1("
.#..#
.....
.....
.#..#
.....
".trim()), 1);
        assert_eq!(part_1("
.....
.....
.##..
.##..
.....
".trim()), 1);
    }

    #[test]
    fn part_1_test_b() {
        assert_eq!(part_1("
#.###
.##.#
##.##
.#.#.
.##.#
".trim()), 1);
        assert_eq!(part_1("
#..#
.##.
.##.
#..#
".trim()), 2);
        assert_eq!(part_1("
#...#
.....
..#.#
.....
#.#.#
".trim()), 2);
        assert_eq!(part_1("
.##..
.##.#
.....
#.##.
..##.
".trim()), 2);
        assert_eq!(part_1("
#.#.#
.....
#.#.#
.....
#.#.#
".trim()), 5);
        assert_eq!(part_1("
#.#.#
.....
#.#.#
.....
#.#.#
".trim()), 5);
        assert_eq!(part_1("
#####
#####
#####
#####
#####
".trim()), 30);
    }

}
