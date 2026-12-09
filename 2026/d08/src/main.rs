use std::fs::read_to_string;

fn content() -> Option<String> {
    read_to_string("./input").ok()
}

fn read_input(data: &str) -> (&str, usize, usize) {
    let it = data
        .trim()
        .lines()
        .filter(|x| !x.trim().is_empty())
        .map(|x| x.split(": ").nth(1).unwrap())
        .collect::<Vec<&str>>();
    (
        it[0],
        it[1].parse::<usize>().unwrap(),
        it[2].parse::<usize>().unwrap(),
    )
}

fn solution_a(input: &str) -> String {
    let (seed, start, length) = read_input(input);
    let mut data: Vec<u8> = Vec::from(seed.as_bytes());

    for step in 1.. {
        if data.len() >= start + length {
            break;
        }
        for i in ((step - 1)..(step + step - 1)).rev() {
            //println!("{i} {}", char::from(data[i]));
            data.push(data[i]);
        }
    }
    let out = String::from_iter(
        data.iter()
            .skip(start - 1)
            .take(length)
            .map(|c| char::from(c.to_ascii_lowercase())),
    );

    out
}

fn get_step(position: usize, seed_length: usize) -> usize {
    assert!(position >= seed_length);
    let under = 1 + 8 * (position - seed_length);
    let step = (under.isqrt() - 1) / 2;
    let b = step_to_pos(step, seed_length);
    assert!(position >= b && position <= b + step);
    step
}

fn step_to_pos(step: usize, seed_length: usize) -> usize {
    seed_length + (step + 1) * step / 2
}

fn solution_b(input: &str) -> String {
    let (seed, position, length) = read_input(input);
    let seed_length = seed.len();
    let position = 100000000000000 + position;
    assert!(length <= 16);
    let mut watch = [position; 16];
    for i in 0..length {
        watch[i] += i - 1;
    }
    for i in length..16 {
        watch[i] = 0;
    }

    let mut n = get_step(position, seed_length);
    let mut b = step_to_pos(n, seed_length);

    while watch.iter().take(length).any(|x| *x > seed_length) {
        for i in 0..length {
            if watch[i] < seed_length {
                continue;
            }
            if watch[i] < b || watch[i] >= b + n {
                n = get_step(watch[i], seed_length);
                b = step_to_pos(n, seed_length);
            }
            assert!(b + n >= watch[i] && b <= watch[i]);
            let d = b + n - watch[i];
            if d <= n {
                watch[i] = n + d;
            }
        }
    }
    println!("{:?}", watch);
    watch
        .iter()
        .take(length)
        .map(|x| seed.chars().nth(*x).unwrap())
        .collect::<String>()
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
        assert_eq!(solution_a(&data), "dceacbed");
    }

    #[test]
    fn test_simple_b() {
        let data = simple().unwrap();
        assert_eq!(solution_b(&data), "edebcaac");
    }

    #[test]
    fn test_solution_a() {
        let c = content().unwrap();
        assert_eq!(solution_a(&c), "ngtrwmtgjwmkktrw");
    }

    #[test]
    fn test_solution_b() {
        let c = content().unwrap();
        assert_eq!(solution_b(&c), "ggmkngjwrtkngjmw");
    }
}
