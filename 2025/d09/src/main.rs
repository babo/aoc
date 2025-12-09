use itertools::Itertools;
use std::fs::read_to_string;

fn content() -> Option<String> {
    read_to_string("./input").ok()
}

fn solve_b(_line: &str) -> usize {
    0
}

fn sq(a: &(usize, usize), b: &(usize, usize)) -> usize {
    let x = if a.0 < b.0 { b.0 - a.0 } else { a.0 - b.0 };
    let y = if a.1 < b.1 { b.1 - a.1 } else { a.1 - b.1 };
    (x + 1) * (y + 1)
}

fn solution_a(input: &str) -> Option<usize> {
    let points: Vec<(usize, usize)> = input
        .lines()
        .map(|x| {
            x.trim()
                .split(',')
                .map(|x| x.parse::<usize>().unwrap())
                .collect_tuple()
                .unwrap()
        })
        .collect();

    let mut brute = 0usize;
    for i in 0..(points.len()) {
        for j in 0..(points.len()) {
            if i != j {
                brute = brute.max(sq(points.get(i).unwrap(), points.get(j).unwrap()))
            }
        }
    }
    Some(brute)
}

fn solution_b(input: &str) -> Option<usize> {
    Some(input.lines().map(|x| solve_b(x.trim())).sum::<usize>())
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
        assert_ne!(content().is_none(), true);
    }

    #[test]
    fn test_simple_a() {
        let data = simple().unwrap();
        assert_eq!(solution_a(&data), Some(50));
    }

    #[test]
    fn test_simple_b() {
        let data = simple().unwrap();
        assert_eq!(solution_b(&data), Some(24));
    }

    #[test]
    fn test_solution_a() {
        let c = content().unwrap();
        let v = solution_a(&c).unwrap();
        assert_eq!(v, 4754955192);
    }

    #[test]
    fn test_solution_b() {
        let c = content().unwrap();
        assert_eq!(solution_b(&c), Some(0));
    }
}
