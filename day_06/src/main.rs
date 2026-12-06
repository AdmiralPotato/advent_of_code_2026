use std::collections::HashMap;
use std::fs::read_to_string;

fn increment_key<T>(map: &mut HashMap<T, i32>, key: T) where T: Eq, T: std::hash::Hash
{
    map.entry(key)
        .and_modify(|e| { *e += 1 })
        .or_insert(1);
}

fn part_1(input: &str) -> i32 {
    let mut map: HashMap<i32, i32> = HashMap::new();
    let mut connections_map: HashMap<i32, i32> = HashMap::new();
    let mut count_of_adjecencies: HashMap<i32, i32> = HashMap::new();
    let lines = input.split("\n");
    for line in lines.into_iter() {
        let (a, rest) = line.split_once("-").unwrap();
        let a:i32 = a.parse().unwrap();
        for b in rest.split(",") {
            let b:i32 = b.parse().unwrap();
            map.insert(a, b);
            map.insert(b, a);
            increment_key(&mut connections_map, a);
            increment_key(&mut connections_map, b);
        }
    }
    for (_key, count) in connections_map.iter() {
        // println!("{key}, {count}");
        increment_key(&mut count_of_adjecencies, *count);
    }
    for (key, count) in count_of_adjecencies.iter() {
        println!("{key}, {count}");
    }
    0
}

fn main() {
    let text_file_string = read_to_string("./day_06/input.txt").expect("It was supposed to work");
    let sample_input = text_file_string.trim();
    let part_1_result = part_1(sample_input);
    println!("WHAT IS part_1_result?? {part_1_result}");
    // WHAT IS part_1_result??
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn part_1_test_a() {
        let input = "
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3".trim();
        assert_eq!(part_1(input), 6)
    }

}
