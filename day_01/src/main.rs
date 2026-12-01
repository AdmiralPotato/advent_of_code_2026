use std::collections::HashMap;
use std::fs::read_to_string;
use std::str::Split;

fn sort_lines_by_occurrences(lines: &Split<&str>) -> Vec<(i32, i32)> {
    let mut map: HashMap<&str, i32> = HashMap::new();
    lines
        .clone()
        .for_each(|line| {
            let value = *map.entry(line).or_default() + 1;
            map.insert(line, value);
        });
    let mut sorted: Vec<(i32, i32)> = map.iter().map(|(key, value)| {
        // println!("key: {key}, value: {value}");
        (
            *value,
            (*key).parse().expect("cannot parse int")
        )
    }).collect();
    sorted.sort();
    sorted
}

fn part_1(lines: &Split<&str>) -> i32 {
    let mut sorted = sort_lines_by_occurrences(lines);
    sorted.reverse();
    sorted.truncate(3);
    // print!("{:?}", sorted);
    sorted.iter().map(|(__,v)| v).product()
}

fn part_2(lines: &Split<&str>) -> i32 {
    let mut sorted = sort_lines_by_occurrences(lines);
    sorted.truncate(3);
    sorted.iter().map(|(__,v)| v).product()
}

fn main() {
    let text_file_string = read_to_string("./day_01/input.txt").expect("It was supposed to work");
    let sample_input = text_file_string.trim().split("\n");
    let part_1_result = part_1(&sample_input);
    let part_2_result = part_2(&sample_input);
    println!("WHAT IS part_1_result?? {part_1_result}");
    println!("WHAT IS part_2_result?? {part_2_result}");
    /*
       WHAT IS part_1_result?? 225441216
    */
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_test() {
        let text_file_string = read_to_string("./input_sample.txt").unwrap();
        let sample_input = text_file_string.trim().split("\n");
        let part_1_result = part_1(&sample_input);
        assert_eq!(part_1_result, 186276);
    }

    #[test]
    fn part_2_test() {
        let text_file_string = read_to_string("./input_sample.txt").unwrap();
        let sample_input = text_file_string.trim().split("\n");
        let part_1_result = part_2(&sample_input);
        assert_eq!(part_1_result, 193050);
    }

}
