use std::collections::HashMap;
use std::fs::read_to_string;

#[derive(Clone)]
enum Places {
    Absolute {
        x: i32,
        y: i32,
    },
    Relative {
        key: String,
        x: i32,
        y: i32,
    },
    Between {
        key_a: String,
        key_b: String,
    }
}

impl Places {
    fn from_str(map: &mut HashMap<String, Places>, line: &str) {
        let (key, rest) = line.split_once(" is ").unwrap();
        let place: Places = match rest {
            s if s.starts_with("at") => {
                let (_, pos) = s.split_once("at ").unwrap();
                let (x, y) = pos.split_once(",").unwrap();
                Places::Absolute {
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                }
            },
            s if s.contains(" from ") => {
                let (pos, key) = s.split_once(" from ").unwrap();
                let (x, y) = pos.split_once(",").unwrap();
                Places::Relative {
                    key: key.to_string(),
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                }
            },
            s if s.contains("between ") => {
                let (_, keys) = s.split_once("between ").unwrap();
                let (key_a, key_b) = keys.split_once(" and ").unwrap();
                Places::Between {
                    key_a: key_a.to_string(),
                    key_b: key_b.to_string(),
                }
            },
            _ => unreachable!()
        };
        map.insert(key.to_string(), place);
    }
    fn solve_for(map: HashMap<String, Places>, key: &str) -> (i32, i32) {
        let place: &Places = map.get(&key.to_string()).unwrap();
        match place {
            Places::Absolute { x, y } => {(*x, *y)}
            Places::Relative { key, x, y } => {
                let coords = Places::solve_for(map.clone(), key);
                (*x + coords.0, *y + coords.1)
            }
            Places::Between { key_a, key_b } => {
                let coords_a = Places::solve_for(map.clone(), key_a);
                let coords_b = Places::solve_for(map.clone(), key_b);
                let diff = (
                    coords_b.0 - coords_a.0,
                    coords_b.1 - coords_a.1,
                );
                (
                    coords_a.0 + (diff.0 / 2),
                    coords_a.1 + (diff.1 / 2),
                )
            }
        }
    }
}

fn part_1(input: &str, locate: &str) -> String {
    let mut map: HashMap<String, Places> = HashMap::new();
    let lines = input.split("\n");
    for line in lines.into_iter() {
        Places::from_str(&mut map, line);
    }
    let (x, y) = Places::solve_for(map, locate);
    format!("{x},{y}").to_string()
}

fn main() {
    let text_file_string = read_to_string("./day_07/input.txt").expect("It was supposed to work");
    let sample_input = text_file_string.trim();
    let part_1_result = part_1(sample_input, "SHOVEL");
    println!("WHAT IS part_1_result?? {part_1_result}");
    // WHAT IS part_1_result??
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn part_1_test_a() {
        let input = "
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
".trim();
        assert_eq!(part_1(input, "SHOVEL"), "10185,13797")
    }

}
