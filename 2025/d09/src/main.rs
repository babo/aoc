use itertools::Itertools;
use std::fs::read_to_string;

fn content() -> Option<String> {
    read_to_string("./input").ok()
}

fn sq(a: &(usize, usize), b: &(usize, usize)) -> usize {
    (a.0.abs_diff(b.0) + 1) * (a.1.abs_diff(b.1) + 1)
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
    for i in 0..(points.len() - 1) {
        for j in (i + 1)..(points.len()) {
            if i != j {
                brute = brute.max(sq(points.get(i).unwrap(), points.get(j).unwrap()))
            }
        }
    }
    Some(brute)
}

fn solution_b(input: &str) -> Option<usize> {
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

    let n = points.len();
    assert!(n > 3);
    let start = if points[0].0 == points[1].0 {
        0usize
    } else {
        1
    };
    let mut hrz: Vec<(usize, usize, usize)> = Vec::new();
    for i in (start..n + start).step_by(2) {
        if points[(i + 2) % n].0 < points[(i + 1) % n].0 {
            hrz.push((
                points[(i + 2) % n].0,
                points[(i + 1) % n].0,
                points[(i + 2) % n].1,
            ));
        } else {
            hrz.push((
                points[(i + 1) % n].0,
                points[(i + 2) % n].0,
                points[(i + 2) % n].1,
            ));
        }
    }
    hrz.sort_by_key(|x| x.2);
    let mut m = 0;

    for i in 0..(hrz.len() - 1) {
        for j in (i + 1)..hrz.len() {
            let y = (hrz[i].2, hrz[j].2);
            let mut x = (hrz[i].0, hrz[j].0);
            let mut v = hrz
                .iter()
                .any(|h| h.2 > y.0 && h.2 < y.1 && h.0 < x.0.max(x.1) && h.1 > x.0.min(x.1));
            if !v {
                let t = (x.0.abs_diff(x.1) + 1) * (y.0.abs_diff(y.1) + 1);
                m = m.max(t);
            }

            x = (hrz[i].0, hrz[j].1);
            v = hrz
                .iter()
                .any(|h| h.2 > y.0 && h.2 < y.1 && h.0 < x.0.max(x.1) && h.1 > x.0.min(x.1));
            if !v {
                let t = (x.0.abs_diff(x.1) + 1) * (y.0.abs_diff(y.1) + 1);
                m = m.max(t);
            }

            x = (hrz[i].1, hrz[j].0);
            v = hrz
                .iter()
                .any(|h| h.2 > y.0 && h.2 < y.1 && h.0 < x.0.max(x.1) && h.1 > x.0.min(x.1));
            if !v {
                let t = (x.0.abs_diff(x.1) + 1) * (y.0.abs_diff(y.1) + 1);
                m = m.max(t);
            }

            x = (hrz[i].1, hrz[j].1);
            v = hrz
                .iter()
                .any(|h| h.2 > y.0 && h.2 < y.1 && h.0 < x.0.max(x.1) && h.1 > x.0.min(x.1));
            if !v {
                let t = (x.0.abs_diff(x.1) + 1) * (y.0.abs_diff(y.1) + 1);
                m = m.max(t);
            }
        }
    }

    Some(m)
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
        assert_eq!(solution_b(&c), Some(1568849600));
    }
}
