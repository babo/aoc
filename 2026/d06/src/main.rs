use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;

fn content() -> Option<String> {
    read_to_string("./input").ok()
}

fn read_to_map(data: &str) -> HashMap<u32, Vec<u32>> {
    data.trim()
        .split_whitespace()
        .fold(HashMap::new(), |mut acc, elem| {
            let mut p = elem.split('-');
            let a: u32 = p.next().map(|x| x.parse().unwrap()).unwrap();
            let mut b: Vec<u32> = p
                .next()
                .map(|x| x.split(',').map(|y| y.parse().unwrap()))
                .unwrap()
                .collect();
            b.iter().for_each(|bk| {
                let bv: &mut Vec<u32> = acc.entry(*bk).or_insert_with(|| Vec::new());
                bv.push(a);
            });
            let av: &mut Vec<u32> = acc.entry(a).or_insert_with(|| Vec::new());
            av.append(&mut b);
            acc
        })
}

fn solution_a(data: &str) -> usize {
    let connections = read_to_map(data);

    let nodes = connections.iter().fold(
        (HashSet::new(), HashSet::new(), HashSet::new()),
        |mut acc, (k, v)| {
            match v.len() {
                2 => acc.0.insert(*k),
                3 => acc.1.insert(*k),
                4 => acc.2.insert(*k),
                _ => unreachable!("should not happen"),
            };
            acc
        },
    );
    println!("{} {} {}", nodes.0.len(), nodes.1.len(), nodes.2.len());

    let mut curr = nodes.0.iter().next().unwrap();
    let mut seen: HashSet<&u32> = HashSet::from([curr]);
    let mut found = false;
    let mut w = 0;
    while !found {
        for neighbour in connections.get(curr).unwrap().iter() {
            if seen.contains(neighbour) || nodes.2.contains(neighbour) {
                continue;
            }
            if nodes.0.contains(&*neighbour) {
                found = true;
                break;
            }
            seen.insert(neighbour);
            curr = neighbour;
            w += 1;
            break;
        }
    }
    println!("{w}");
    curr = nodes.0.iter().next().unwrap();
    seen = HashSet::from([curr]);
    let mut n1: &u32 = connections.get(curr).unwrap().iter().nth(0).unwrap();
    let mut n2: &u32 = connections.get(curr).unwrap().iter().nth(1).unwrap();
    let mut n = 0;
    while n * 2 < w {
        seen.insert(n1);
        seen.insert(n2);
        let other: HashSet<&u32> = HashSet::from_iter(connections.get(n1).unwrap().iter());
        let ac: Vec<&u32> = connections
            .get(n2)
            .unwrap()
            .iter()
            .filter(|x| other.contains(x) && !seen.contains(x) && nodes.2.contains(x))
            .collect();
        curr = ac[0];
        seen.insert(curr);
        n += 1;
        let ab: Vec<&u32> = connections
            .get(curr)
            .unwrap()
            .iter()
            .filter(|x| !seen.contains(x))
            .collect();
        n1 = ab[0];
        n2 = ab[1];
    }
    *curr as usize
}

fn solution_b(data: &str, destination: u32) -> usize {
    let connections = read_to_map(data);

    let nodes = connections.iter().fold(
        (HashSet::new(), HashSet::new(), HashSet::new()),
        |mut acc, (k, v)| {
            match v.len() {
                2 => acc.0.insert(*k),
                3 => acc.1.insert(*k),
                4 => acc.2.insert(*k),
                _ => unreachable!("should not happen"),
            };
            acc
        },
    );
    let origo = nodes.0.iter().next().unwrap();
    let mut seen = HashSet::from([*origo]);
    let mut cx: HashMap<u32, u32> = HashMap::new();
    let mut cy: HashMap<u32, u32> = HashMap::new();
    cx.insert(*origo, 0);
    cy.insert(*origo, 0);

    let mut visit_axis =
        |start: u32, offset: u32, horizontal: bool, visit: &HashSet<u32>| -> Vec<u32> {
            let mut p = start;
            let mut next = Vec::new();
            for x in offset + 1.. {
                println!("> {p} {x} {offset}");
                seen.insert(p);
                if horizontal {
                    cx.insert(p, x);
                    cy.insert(p, offset);
                } else {
                    cx.insert(p, offset);
                    cy.insert(p, x);
                }
                let mut found = false;
                for q in connections.get(&p).unwrap().iter() {
                    if seen.contains(q) {
                        continue;
                    }
                    if visit.contains(&q) {
                        found = true;
                        p = *q;
                        break;
                    }
                    if nodes.2.contains(q) {
                        next.push(*q);
                    } else {
                        p = *q;
                    }
                }
                if !found {
                    seen.insert(p);
                    if horizontal {
                        cx.insert(p, x + 1);
                        cy.insert(p, offset);
                    } else {
                        cx.insert(p, offset);
                        cy.insert(p, x + 1);
                    }
                    break;
                }
            }
            if visit.is_empty() { Vec::new() } else { next }
        };

    let mut start = *origo;
    let mut round: HashSet<u32> = nodes.1.iter().copied().collect();
    for _ in 0..100 {
        println!("{start}");
        let p = connections.get(&start).unwrap()[0];
        let n1 = visit_axis(p, 0, true, &round);
        let p = connections.get(&start).unwrap()[1];
        let n2 = visit_axis(p, 0, false, &round);
        if n1.is_empty() || n2.is_empty() {
            break;
        }
        assert!(n1[0] == n2[0], "they should match");
        start = n1[0];
        round.clear();
        round.extend(n1.iter());
        round.extend(n2.iter());
        // round.remove(&start);
    }

    println!("O: {origo}");
    let mut keys = cy.keys().copied().collect::<Vec<u32>>();
    keys.sort();
    for p in keys.iter() {
        println!("{p} ({}, {})", cx.get(p).unwrap(), cy.get(p).unwrap());
    }
    println!("{} {}", connections.len(), cy.len());
    assert!(
        connections.len() == cy.len(),
        "they should be the same size"
    );
    0
}

fn main() {
    let c = content().unwrap();

    let a = solution_a(&c);
    let b = solution_b(&c, 2026);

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
        assert_eq!(solution_a(&data), 6);
    }

    #[test]
    fn test_simple_b() {
        let data = simple().unwrap();
        assert_eq!(solution_b(&data, 7), 11000022);
    }

    #[test]
    fn test_solution_a() {
        let c = content().unwrap();
        assert_eq!(solution_a(&c), 972);
    }

    #[test]
    fn test_solution_b() {
        let c = content().unwrap();
        assert_eq!(solution_b(&c, 2026), 42);
    }
}
