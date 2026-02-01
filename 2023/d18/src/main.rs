use itertools::Itertools;
use std::fs::read_to_string;

fn content() -> Option<String> {
    read_to_string("./input.txt").ok()
}

fn parse_1(line: &str) -> (u8, usize) {
    let a: (&str, &str) = line
        .split_ascii_whitespace()
        .take(2)
        .collect_tuple()
        .unwrap();
    (
        match a.0.chars().next().unwrap() {
            'U' => 3,
            'D' => 1,
            'R' => 0,
            'L' => 2,
            _ => unimplemented!("What a dir"),
        },
        a.1.parse::<usize>().unwrap(),
    )
}

fn parse_2(line: &str) -> (u8, usize) {
    let code = line.split_ascii_whitespace().skip(2).next().unwrap();
    let code = code
        .chars()
        .map(|x| x.to_digit(16))
        .filter(|x| x.is_some())
        .map(|x| x.unwrap() as usize)
        .collect_vec();
    let d = *code.iter().last().unwrap();
    let n = code
        .iter()
        .rev()
        .skip(1)
        .rev()
        .fold(0usize, |accu, x| accu * 16 + x);

    ((d % 4) as u8, n)
}

fn solution_c(input: &str, parse: fn(&str) -> (u8, usize)) -> Option<usize> {
    let simplified: Vec<(u8, usize)> = input
        .lines()
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .map(parse)
        .collect_vec();

    // Shoelace formula
    let fi = *simplified.first().unwrap();
    let la = *simplified.last().unwrap();
    let cw = fi.0 == 0 || la.0 == 0;

    let result = simplified
        .iter()
        .fold((0, la.0, 0i64, 0i64), |(acc, d1, x1, y1), (d, ll)| {
            let l = *ll as i64 * 2;
            let (x2, y2) = match *d {
                0 => (x1 + l, y1),
                1 => (x1, y1 + l),
                2 => (x1 - l, y1),
                3 => (x1, y1 - l),
                _ => unimplemented!("What a dir"),
            };
            let _delta = match (d1, d) {
                (0, 1) => {
                    if cw {
                        (-1, 1)
                    } else {
                        (1, -1)
                    }
                }
                (0, 3) => {
                    if cw {
                        (-1, 1)
                    } else {
                        (1, -1)
                    }
                }
                (1, 0) => {
                    if cw {
                        (-1, 1)
                    } else {
                        (1, -1)
                    }
                }
                (1, 2) => {
                    if cw {
                        (-1, 1)
                    } else {
                        (1, -1)
                    }
                }
                (2, 1) => {
                    if cw {
                        (-1, 1)
                    } else {
                        (1, -1)
                    }
                }
                (2, 3) => {
                    if cw {
                        (-1, 1)
                    } else {
                        (1, -1)
                    }
                }
                (3, 0) => {
                    if cw {
                        (-1, 1)
                    } else {
                        (1, -1)
                    }
                }
                (3, 2) => {
                    if cw {
                        (-1, 1)
                    } else {
                        (1, -1)
                    }
                }
                _ => unimplemented!("Unknown combination"),
            };
            (acc, *d, x2, y2)
        });
    println!("{:?}", result);

    Some(0 as usize)
}

fn main() {
    let c = content().unwrap();

    let a = solution_c(&c, parse_1);
    let b = solution_c(&c, parse_2);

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
    fn test_square_cw() {
        let data = "R 10 a\nD 10 n \nL 10 a\nU 10 a\n";
        assert_eq!(solution_c(&data, parse_1), Some(121));
    }

    #[test]
    fn test_square_ccw() {
        let data = "D 10 a\nR 10 n \nU 10 a\nL 10 a\n";
        assert_eq!(solution_c(&data, parse_1), Some(121));
    }

    #[test]
    fn test_simple_a() {
        let data = simple().unwrap();
        assert_eq!(solution_c(&data, parse_1), Some(62));
    }

    #[test]
    fn test_parsing() {
        assert_eq!(parse_2("a b (70c710)"), (0, 461937));
        assert_eq!(parse_2("a b (0dc571)"), (1, 56407));
        assert_eq!(parse_2("a b (5713f0)"), (0, 356671));
        assert_eq!(parse_2("a b (d2c081)"), (1, 863240));
        assert_eq!(parse_2("a b (59c680)"), (0, 367720));
        assert_eq!(parse_2("a b (411b91)"), (1, 266681));
        assert_eq!(parse_2("a b (8ceee2)"), (2, 577262));
        assert_eq!(parse_2("a b (caa173)"), (3, 829975));
        assert_eq!(parse_2("a b (1b58a2)"), (2, 112010));
        assert_eq!(parse_2("a b (caa171)"), (1, 829975));
        assert_eq!(parse_2("a b (7807d2)"), (2, 491645));
        assert_eq!(parse_2("a b (a77fa3)"), (3, 686074));
        assert_eq!(parse_2("a b (015232)"), (2, 5411));
        assert_eq!(parse_2("a b (7a21e3)"), (3, 500254));
    }

    #[test]
    fn test_simple_b() {
        let data = simple().unwrap();
        assert_eq!(solution_c(&data, parse_2), Some(952408144115));
    }

    #[test]
    fn test_solution_a() {
        let c = content().unwrap();
        assert_eq!(solution_c(&c, parse_1), Some(61661));
    }

    #[test]
    fn test_solution_b() {
        let c = content().unwrap();
        assert_eq!(solution_c(&c, parse_2), Some(1));
    }
}
