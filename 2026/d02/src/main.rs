use std::collections::HashMap;
use std::collections::HashSet;
use std::fs::read_to_string;

fn content() -> Option<String> {
    read_to_string("./input").map(|x| x.trim().to_string()).ok()
}

fn solution_a(input: &str) -> Option<usize> {
    let waypoints: &'static str = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv";
    let n = waypoints.len();
    let mut i = 0usize;
    for c in input.chars() {
        if waypoints.chars().nth(i % n) == Some(c) {
            i += 1;
        }
        while waypoints.chars().nth(i % n) != Some(c) {
            i += 1;
        }
    }

    Some(i)
}

fn solution_b(input: &str) -> Option<usize> {
    let waypoints: &'static str = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv";
    let mut prg: HashMap<char, usize> = input.chars().fold(HashMap::new(), |mut m, c| {
        m.entry(c).and_modify(|c| *c += 1).or_insert(1);
        m
    });
    println!("{input} => {:?}", prg);
    let n = waypoints.len();
    let mut i = 0usize;
    while !prg.is_empty() {
        let mut available: HashSet<char> = prg.keys().copied().collect();
        for step in 1usize.. {
            let c = waypoints.chars().nth((i + step) % n).unwrap();
            if available.take(&c).is_some() && available.is_empty() {
                let r = prg
                    .get_mut(&c)
                    .map(|v| {
                        *v -= 1usize;
                        *v
                    })
                    .unwrap();
                println!("{c} {r} {step}");
                if r == 0 {
                    prg.remove(&c);
                }
                i += step;
                break;
            }
        }
    }
    Some(i)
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

    #[test]
    fn test_file_reading() {
        assert!(!content().is_none());
    }

    #[test]
    fn test_simple_a1() {
        assert_eq!(solution_a("obbvb"), Some(16));
    }

    #[test]
    fn test_simple_a2() {
        assert_eq!(solution_a("roygbv"), Some(11));
    }

    #[test]
    fn test_simple_a3() {
        assert_eq!(solution_a("vbgyor"), Some(30));
    }

    #[test]
    fn test_simple_a4() {
        assert_eq!(solution_a("vvvvvv"), Some(35));
    }

    #[test]
    fn test_simple_b1() {
        assert_eq!(solution_b("rybryb"), Some(32));
    }

    #[test]
    fn test_simple_b2() {
        assert_eq!(solution_b("vrvbvg"), Some(33));
    }

    #[test]
    fn test_simple_b3() {
        assert_eq!(solution_b("groovyyoyo"), Some(55));
    }

    #[test]
    fn test_simple_b4() {
        assert_eq!(solution_b("roygbvroygbvroygbv"), Some(103));
    }

    #[test]
    fn test_solution_a() {
        let c = content().unwrap();
        assert_eq!(solution_a(&c), Some(3457));
    }

    #[test]
    fn test_solution_b() {
        let c = content().unwrap();
        assert_eq!(solution_b(&c), Some(5581));
    }
}
