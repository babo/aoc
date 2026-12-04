use std::fs::read_to_string;
use std::time::Instant;

fn content() -> Option<String> {
    read_to_string("./input").ok()
}

fn solution_a(input: &str) -> Option<usize> {
    let n = input.trim().find('\n').unwrap();
    let bytes = input.trim().as_bytes();

    let mut count = 0usize;
    for x in 0..n {
        for y in 0..n {
            if bytes[y * (n + 1) + x] != b'#' {
                continue;
            }
            for w in 1..=n - 1 {
                if x + w >= n || y + w >= n {
                    break;
                }
                if bytes[y * (n + 1) + x + w] == b'#'
                    && bytes[(y + w) * (n + 1) + x] == b'#'
                    && bytes[(y + w) * (n + 1) + x + w] == b'#'
                {
                    count += 1;
                }
            }
        }
    }
    //println!("count: {count}");
    Some(count)
}

fn solution_b(input: &str) -> Option<usize> {
    let n = input.trim().find('\n').unwrap();
    let bytes = input.trim().as_bytes();
    let nb = bytes.len();

    let mut count = 0usize;

    for x in 0..=n {
        for y in 0..=n {
            for s in 0..=n - x {
                let a = x + s + (n + 1) * (y);
                if a >= nb {
                    break;
                }
                if bytes[a] != b'#' {
                    continue;
                }
                for w in 1..=n {
                    if x + w >= n || y + w >= n || s >= w {
                        continue;
                    }

                    let b = x + w + (n + 1) * (y + s);
                    let c = x + (n + 1) * (y + w - s);
                    let d = x + w - s + (n + 1) * (y + w);
                    if bytes[b] == b'#' && bytes[c] == b'#' && bytes[d] == b'#' {
                        count += 1;
                    }
                }
            }
        }
    }

    println!("count: {count}");
    Some(count)
}

fn main() {
    let c = content().unwrap();

    let start = Instant::now();
    let a = solution_a(&c);
    let b = solution_b(&c);
    let duration = start.elapsed();

    println!("Step A: {:?}", a);
    println!("Step B: {:?}", b);
    println!("Duration: {:?}", duration)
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
        assert_eq!(solution_a(&data), Some(30));
    }

    #[test]
    fn test_simple_b() {
        let data = read_to_string("./simple_b.txt").ok().unwrap();
        let mut input: String = String::new();
        let mut correct = 0usize;
        for line in data.trim().lines() {
            if line.trim() == "" {
                if !input.is_empty() {
                    println!("{input}");
                    assert_eq!(solution_b(&input), Some(correct));
                }
                input = String::new();
                correct = 0;
                continue;
            }
            if correct == 0 {
                correct = line.parse().unwrap();
            } else {
                input += line;
                input.push('\n');
            }
        }
    }

    #[test]
    fn test_solution_a() {
        let c = content().unwrap();
        assert_eq!(solution_a(&c), Some(329));
    }

    #[test]
    fn test_solution_b() {
        let c = content().unwrap();
        assert_eq!(solution_b(&c), Some(1622));
    }
}
