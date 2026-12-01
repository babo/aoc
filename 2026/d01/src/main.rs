use std::fs::read_to_string;

fn content() -> Option<String> {
    read_to_string("./input").ok()
}

fn solve_a(input: Vec<usize>) -> usize {
    let mut values = [0usize; 1000];
    input.iter().for_each(|i| values[*i] += 1);
    let abc = (0..1000).fold((0usize, 0usize, 0usize), |(a, b, c), i| {
        let count = values[i];
        if count > values[a] {
            return (i, a, b);
        }
        if count > values[b] {
            return (a, i, b);
        }
        if count > values[c] {
            return (a, b, i);
        }
        (a, b, c)
    });

    abc.0 * abc.1 * abc.2
}

fn solve_b(input: Vec<usize>) -> usize {
    let mut values = [0usize; 1001];
    values[1000] = 1000;
    input.iter().for_each(|i| values[*i] += 1);
    let abc = (0..1000).fold((1000usize, 1000usize, 1000usize), |(a, b, c), i| {
        if let count = values[i]
            && count > 0
        {
            if count < values[a] {
                return (i, a, b);
            }
            if count < values[b] {
                return (a, i, b);
            }
            if count < values[c] {
                return (a, b, i);
            }
        }
        (a, b, c)
    });

    abc.0 * abc.1 * abc.2
}

fn conv(input: &str) -> Vec<usize> {
    input
        .lines()
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .map(|x| x.parse::<usize>().unwrap())
        .collect()
}

fn solution_a(input: &str) -> Option<usize> {
    Some(solve_a(conv(input)))
}

fn solution_b(input: &str) -> Option<usize> {
    Some(solve_b(conv(input)))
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
        assert_eq!(solution_a(&data), Some(186276usize));
    }

    #[test]
    fn test_simple_b() {
        let data = simple().unwrap();
        assert_eq!(solution_b(&data), Some(193050));
    }

    #[test]
    fn test_solution_a() {
        let c = content().unwrap();
        assert_eq!(solution_a(&c), Some(65837772));
    }

    #[test]
    fn test_solution_b() {
        let c = content().unwrap();
        assert_eq!(solution_b(&c), Some(49776384));
    }
}
