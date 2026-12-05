use std::fs::read_to_string;

fn process_line(line: &str) -> i32 {
    let mut state: String = "0".into();
    println!("line:{line}");
    let line = line
        .replace("][","|")
        .replace("[","")
        .replace("]","");
    let splitsy_diddle = line.split("|");
    for instruction in splitsy_diddle {
        match instruction {
            x if x.contains("oct") => {
                println!("octobibble");
                state = format!("{:o}", state.parse::<i32>().unwrap())
            },
            x if x.contains("bksp") => {
                println!("backspibble");
                let mut chars: Vec<char> = state.chars().collect();
                chars.pop();
                state = chars.iter().collect();
            },
            x if x.contains("->") => {
                println!("replacibibble:{x}");
                let (a, b) = x.split_once("->").unwrap();
                state = state.replace(a, b);
            },
            x if x.contains("/") => {
                println!("divivibibble:{x}");
                let x: i32 = x.replace("/", "").parse().unwrap();
                let parsed_state: i32 = state.parse().unwrap();
                state = (parsed_state / x).to_string();
            },
            x if x.contains("*") => {
                println!("multiplibble:{x}");
                let x: i32 = x.replace("*", "").parse().unwrap();
                let parsed_state: i32 = state.parse().unwrap();
                state = (parsed_state * x).to_string();
            },
            x if x.parse::<f64>().is_ok() => {
                println!("numeric:{x}");
                state += x;
            },
            x => println!("unhandled:{x}"),
        }
        println!("state:{state}");
    }
    state.parse::<i32>().expect("could not parse state into return value")
}

fn part_1(input: &str) -> i32 {
    let mut total = 0;
    let lines = input.split("\n");
    for line in lines.into_iter() {
        total += process_line(line);
    }
    total
}

fn main() {
    let text_file_string = read_to_string("./day_05/input.txt").expect("It was supposed to work");
    let sample_input = text_file_string.trim();
    let part_1_result = part_1(sample_input);
    println!("WHAT IS part_1_result?? {part_1_result}");
    // WHAT IS part_1_result??
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_process_line(input: &str) {
        let mut split = input.split(": ");
        let expected = split.next()
            .expect("could not get expected value")
            .parse::<i32>()
            .expect("could not parse expected value");
        let sequence = split.next().expect("there should have been a sequence but sadly no");
        assert_eq!(process_line(sequence), expected)
    }

    #[test] fn part_1_test_a() {test_process_line("0: [0]");}
    #[test] fn part_1_test_b() {test_process_line("1: [9][oct][bksp]");}
    #[test] fn part_1_test_c() {test_process_line("2: [9][/2][/2]");}
    #[test] fn part_1_test_d() {test_process_line("4: [9][/2]");}
    #[test] fn part_1_test_e() {test_process_line("5: [9][oct][/2]");}
    #[test] fn part_1_test_f() {test_process_line("8: [9][*9][bksp]");}
    #[test] fn part_1_test_g() {test_process_line("9: [9]");}
    #[test] fn part_1_test_h() {test_process_line("11: [9][oct]");}
    #[test] fn part_1_test_i() {test_process_line("13: [9][oct][oct]");}
    #[test] fn part_1_test_j() {test_process_line("36: [9][/2][*9]");}
    #[test] fn part_1_test_k() {test_process_line("40: [9][*9][/2]");}
    #[test] fn part_1_test_l() {test_process_line("49: [9][9][/2]");}
    #[test] fn part_1_test_m() {test_process_line("81: [9][*9]");}
    #[test] fn part_1_test_n() {test_process_line("89: [9][*9][1->9]");}
    #[test] fn part_1_test_o() {test_process_line("99: [9][9]");}
    #[test] fn part_1_test_p() {test_process_line("119: [9][oct][9]");}
    #[test] fn part_1_test_q() {test_process_line("121: [9][*9][oct]");}
    #[test] fn part_1_test_r() {test_process_line("143: [9][9][oct]");}
    #[test] fn part_1_test_s() {test_process_line("729: [9][*9][*9]");}
    #[test] fn part_1_test_t() {test_process_line("819: [9][*9][9]");}
    #[test] fn part_1_test_u() {test_process_line("891: [9][9][*9]");}
    #[test] fn part_1_test_v() {test_process_line("999: [9][9][9]");}

}
