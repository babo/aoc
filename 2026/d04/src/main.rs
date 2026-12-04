use std::fs::read_to_string;

fn content() -> Option<String> {
    read_to_string("./input").ok()
}

fn solve_a(line: &str) -> usize {
    let n = line.len();
    for w in 1..=n {
        let mut success = true;
        for i in 0..w {
            let mut c = line.chars().nth(i).unwrap();
            for j in 1.. {
                if i + j * w >= n {
                    break;
                }
                let rc = line.chars().nth(i + j * w).unwrap();
                if rc != '?' {
                    if c == '?' {
                        c = rc;
                    }
                    if rc != c {
                        success = false;
                        break;
                    }
                }
            }
            if !success {
                break;
            }
        }
        if success {
            return w;
        }
    }
    n
}

fn solution_a(input: &str) -> Option<usize> {
    Some(
        input
            .lines()
            .map(|x| {
                let w = solve_a(x.trim());
                println!("{x} {w}");
                w
            })
            .sum::<usize>(),
    )
}

fn solution_b(input: &str) -> Option<usize> {
    let c: String = input.chars().filter(|x| !x.is_whitespace()).collect();
    solution_a(&c)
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
        assert_eq!(solution_a(&data), Some(16));
    }

    #[test]
    fn test_simple_b() {
        let data = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        assert_eq!(solution_b(data), Some(16));
    }

    #[test]
    fn test_solution_a() {
        let c = content().unwrap();
        assert_eq!(solution_a(&c), Some(7993));
    }

    #[test]
    fn test_solution_b() {
        let c = content().unwrap();
        assert_eq!(solution_b(&c), Some(1709));
    }
}
