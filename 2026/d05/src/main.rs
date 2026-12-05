use std::collections::HashMap;
use std::collections::HashSet;
use std::fs::read_to_string;

fn content() -> Option<String> {
    read_to_string("./input").ok()
}

#[derive(Debug)]
enum Button {
    Digit(u32),
    Mult(u32),
    Div(u32),
    Repl(char, char),
    Oct,
    Bksp,
}

fn apply_button(b: &Button, num: u32) -> u32 {
    match b {
        Button::Digit(d) => num * 10 + d,
        Button::Mult(d) => num * d,
        Button::Div(d) => num / d,
        Button::Repl(a, b) => num.to_string().replace(*a, &b.to_string()).parse().unwrap(),
        Button::Oct => format!("{num:o}").parse().unwrap(),
        Button::Bksp => num / 10,
    }
}

fn to_button(line: &str) -> Vec<Button> {
    line.trim()
        .split_ascii_whitespace()
        .map(|b| {
            if b.starts_with("[*") {
                let d = b.chars().nth(2).map(|d| d.to_digit(10).unwrap()).unwrap();
                Button::Mult(d)
            } else if b.starts_with("[/") {
                let d = b.chars().nth(2).map(|d| d.to_digit(10).unwrap()).unwrap();
                Button::Div(d)
            } else if b.chars().nth(1).is_some_and(|c| c.is_numeric()) {
                if b.contains("->") {
                    Button::Repl(b.chars().nth(1).unwrap(), b.chars().nth(4).unwrap())
                } else {
                    Button::Digit(b.chars().nth(1).map(|c| c.to_digit(10).unwrap()).unwrap())
                }
            } else {
                match b {
                    "[bksp]" => Button::Bksp,
                    "[oct]" => Button::Oct,
                    _ => unreachable!("should never happen: {b}"),
                }
            }
        })
        .collect()
}

fn solution(input: &str, limit: Option<usize>) -> usize {
    let buttons = to_button(input);
    let mut vals = HashSet::new();
    let mut res = HashMap::<(u32, usize), u32>::new();
    vals.insert(0u32);

    for i in 0.. {
        let mut round = HashSet::new();
        vals.iter().for_each(|num| {
            buttons.iter().enumerate().for_each(|(i, b)| {
                res.entry((*num, i)).or_insert_with(|| {
                    let nv = apply_button(b, *num);
                    if nv <= 9999 {
                        round.insert(nv);
                    }
                    nv
                });
            })
        });
        vals.extend(round.iter());
        if round.is_empty() || limit.is_some_and(|l| i >= l) {
            break;
        }
    }

    vals.iter().map(|x| *x as usize).sum()
}
fn solution_a(input: &str) -> Option<usize> {
    Some(solution(input, Some(2)))
}

fn solution_b(input: &str) -> Option<usize> {
    Some(solution(input, None))
}

fn main() {
    let c = content().unwrap();

    let a = solution_a(&c);
    let b = solution_b(&c);

    println!("Step A: {:?}", a);
    println!("Step B: {:?}", b);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn simple() -> Option<String> {
        read_to_string("./simple.txt").ok()
    }

    #[test]
    fn test_file_reading() {
        assert!(!content().is_none());
    }

    #[test]
    fn test_simple_a() {
        let data = simple().unwrap();
        assert_eq!(solution_a(&data), Some(4268));
    }

    #[test]
    fn test_simple_b() {
        let data = simple().unwrap();
        assert_eq!(solution_b(&data), Some(35332647));
    }

    #[test]
    fn test_solution_a() {
        let c = content().unwrap();
        assert_eq!(solution_a(&c), Some(14845));
    }

    #[test]
    fn test_solution_b() {
        let c = content().unwrap();
        assert_eq!(solution_b(&c), Some(42224328));
    }
}
