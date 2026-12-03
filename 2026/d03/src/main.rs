use std::fs::read_to_string;

fn content() -> Option<String> {
    read_to_string("./input").ok()
}

fn solution_a(input: &str) -> Option<usize> {
    let n = input.trim().find('\n').unwrap();
    let mut count = 0usize;
    for w in 1..=n {
        for x in 0..n - w {
            for y in 0..n - w {
                if input.chars().nth(y * (n + 1) + x) == Some('#')
                    && input.chars().nth(y * (n + 1) + x + w) == Some('#')
                    && input.chars().nth((y + w) * (n + 1) + x) == Some('#')
                    && input.chars().nth((y + w) * (n + 1) + x + w) == Some('#')
                {
                    count += 1;
                }
            }
        }
    }
    println!("count: {count}");
    Some(count)
}

fn solution_b(input: &str) -> Option<usize> {
    let n = input.trim().find('\n').unwrap();
    let mut count = 0usize;
    for w in 1..=n {
        for x in 0..n - w {
            for y in 0..n - w {
                for s in 0..w {
                    let a = x + s + (n + 1) * (y);
                    let b = x + w + (n + 1) * (y + s);
                    let c = x + (n + 1) * (y + w - s);
                    let d = x + w - s + (n + 1) * (y + w);
                    if input.chars().nth(a) == Some('#')
                        && input.chars().nth(b) == Some('#')
                        && input.chars().nth(c) == Some('#')
                        && input.chars().nth(d) == Some('#')
                    {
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
