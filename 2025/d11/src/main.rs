use itertools::Itertools;
use std::collections::HashMap;
use std::collections::HashSet;
use std::fs::read_to_string;

fn content() -> Option<String> {
    read_to_string("./input").ok()
}

fn visit(input: &str, start: &str, goal: &str, forbidden: &str) -> Option<usize> {
    let fb = HashSet::<&str>::from_iter(forbidden.split_ascii_whitespace());

    let nodes = input
        .lines()
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .fold(HashMap::<&str, &str>::new(), |mut acc, x| {
            let kv = x.split(": ").collect_tuple::<(&str, &str)>().unwrap();
            acc.insert(kv.0, kv.1);
            acc
        });
    let mut count = HashMap::<&str, usize>::new();
    let mut up: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut visit = vec![start];
    while !visit.is_empty() {
        let k = visit.pop().unwrap();
        count.insert(k, 0);
        nodes.get(k).unwrap().split(' ').for_each(|n| {
            if !fb.contains(n) {
                if up.contains_key(n) {
                    up.get_mut(n).map(|v| v.push(k));
                } else {
                    up.insert(n, vec![k]);
                }
                if n != goal && !count.contains_key(n) {
                    visit.push(n);
                }
            }
        });
    }
    visit.push(goal);
    while !visit.is_empty() {
        let k = visit.pop().unwrap();
        up.get(k).map(|v| {
            v.iter().for_each(|uv| {
                count.get_mut(*uv).map(|x| *x += 1);
                if *uv != start {
                    visit.push(uv);
                }
            })
        });
    }
    count.get(start).map(|x| *x)
}

fn inner(
    key: &str,
    goal: &str,
    nodes: &HashMap<&str, &str>,
    fb: &HashSet<&str>,
    seen: &Vec<String>,
) -> usize {
    if key == goal {
        return 1;
    }
    let mut seen = seen.clone();
    let s = HashSet::<&String>::from_iter(seen.iter());
    if fb.contains(key) || s.contains(&key.to_string()) {
        return 0;
    }

    seen.push(key.to_string());
    nodes
        .get(key)
        .iter()
        .map(|k| inner(k, goal, nodes, fb, &seen))
        .sum()
}

fn rec(input: &str, start: &str, goal: &str, forbidden: &str) -> Option<usize> {
    let fb = HashSet::<&str>::from_iter(forbidden.split_ascii_whitespace());

    let nodes = input
        .lines()
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .fold(HashMap::<&str, &str>::new(), |mut acc, x| {
            let kv = x.split(": ").collect_tuple::<(&str, &str)>().unwrap();
            acc.insert(kv.0, kv.1);
            acc
        });

    Some(inner(start, goal, &nodes, &fb, &Vec::<String>::new()))
}

fn solution_a(input: &str) -> Option<usize> {
    visit(input, "you", "out", "")
}

fn solution_b(input: &str) -> Option<usize> {
    let fft = visit(input, "svr", "fft", "out dac").unwrap();

    let cr2 = if fft != 0 {
        visit(input, "fft", "dac", "out svr").unwrap()
    } else {
        0
    };

    let go2 = if cr2 != 0 {
        visit(input, "dac", "out", "fft svr").unwrap()
    } else {
        0
    };

    let dac = rec(input, "svr", "dac", "out fft").unwrap();

    let cr1 = if dac != 0 {
        rec(input, "dac", "fft", "out svr").unwrap()
    } else {
        0
    };

    let go1 = if cr1 != 0 {
        rec(input, "fft", "out", "dac svr").unwrap()
    } else {
        0
    };

    Some(dac * cr1 * go1 + fft * cr2 * go2)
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
        assert_eq!(solution_a(&data), Some(5));
    }

    #[test]
    fn test_simple_b() {
        let data = "svr: aaa bbb
        aaa: fft
        fft: ccc
        bbb: tty
        tty: ccc
        ccc: ddd eee
        ddd: hub
        hub: fff
        eee: dac
        dac: fff
        fff: ggg hhh
        ggg: out
        hhh: out";
        assert_eq!(solution_b(&data), Some(2));
    }

    #[test]
    fn test_solution_a() {
        let c = content().unwrap();
        assert_eq!(solution_a(&c), Some(506));
    }

    #[test]
    fn test_solution_b() {
        let c = content().unwrap();
        let r = solution_b(&c);
        assert_eq!(r, Some(385912350172800));
    }
}
