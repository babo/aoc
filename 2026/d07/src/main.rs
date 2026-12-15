use std::collections::HashMap;
use std::collections::HashSet;
use std::fs::read_to_string;

#[derive(Debug, Clone, Copy)]
enum Position {
    At(i32, i32),
    Between(usize, usize),
    Relative(i32, i32, usize),
}

fn read_instructions(data: &str, look_for: &str) -> (Vec<(usize, Position)>, usize) {
    let (done, key_map) = data.trim().lines().filter(|x| !x.trim().is_empty()).fold(
        (Vec::new(), HashMap::new()),
        |(mut accu, mut keys), line| {
            let mut it = line.split_ascii_whitespace();
            let counter = keys.len();
            let key_s = it.next().unwrap();
            let key: usize = *keys.entry(key_s).or_insert(counter);
            if line.contains("is between") {
                // SHOVEL is between F and C
                let counter = keys.len();
                let a: usize = *keys.entry(it.nth(2).unwrap()).or_insert(counter);
                let counter = keys.len();
                let b: usize = *keys.entry(it.nth(1).unwrap()).or_insert(counter);
                let val = Position::Between(a, b);
                accu.push((key, val));
            } else if line.contains(" from ") {
                // G is +0,-0 from H
                let xy = it
                    .nth(1)
                    .map(|coord| {
                        let mut xy = coord.split(',');
                        let x = xy.next().map(|x| x.parse::<i32>().unwrap()).unwrap();
                        let y = xy.next().map(|x| x.parse::<i32>().unwrap()).unwrap();
                        (x, y)
                    })
                    .unwrap();
                let counter = keys.len();
                let other: usize = *keys.entry(it.nth(1).unwrap()).or_insert(counter);
                accu.push((key, Position::Relative(xy.0, xy.1, other)));
            } else {
                // E is at 10379,13888
                let val = it
                    .nth(2)
                    .map(|coord| {
                        let mut xy = coord.split(',');
                        let x = xy.next().map(|x| x.parse::<i32>().unwrap()).unwrap();
                        let y = xy.next().map(|x| x.parse::<i32>().unwrap()).unwrap();
                        Position::At(x, y)
                    })
                    .unwrap();
                accu.push((key, val));
            };
            (accu, keys)
        },
    );

    println!("Key map: {:?} {}", &key_map.len(), done.len());
    (done, *key_map.get(look_for).unwrap())
}

fn content() -> Option<String> {
    read_to_string("./input").ok()
}

fn solution(input: &str, look_for: &str) -> Option<(i32, i32)> {
    let (instructions, main_key) = read_instructions(input, look_for);
    let instructions: HashMap<usize, Vec<Position>> =
        instructions
            .iter()
            .fold(HashMap::new(), |mut accu, (k, v)| {
                accu.entry(*k).or_insert_with(|| Vec::new()).push(*v);
                accu
            });

    let mut dependencies: HashMap<usize, HashSet<usize>> =
        instructions
            .iter()
            .fold(HashMap::new(), |mut accu, (key, values)| {
                values.iter().for_each(|value| match *value {
                    Position::At(_, _) => (),
                    Position::Relative(_, _, from) => {
                        accu.entry(from)
                            .or_insert_with(|| HashSet::new())
                            .insert(*key);
                        accu.entry(*key)
                            .or_insert_with(|| HashSet::new())
                            .insert(from);
                    }
                    Position::Between(a, b) => {
                        accu.entry(a).or_insert_with(|| HashSet::new()).insert(*key);
                        accu.entry(b).or_insert_with(|| HashSet::new()).insert(*key);
                        accu.entry(a).or_insert_with(|| HashSet::new()).insert(b);
                        accu.entry(b).or_insert_with(|| HashSet::new()).insert(a);
                        accu.entry(*key).or_insert_with(|| HashSet::new()).insert(a);
                        accu.entry(*key).or_insert_with(|| HashSet::new()).insert(b);
                    }
                });
                accu
            });
    let mut coord = instructions
        .iter()
        .fold(HashMap::new(), |mut accu, (key, values)| {
            values.iter().for_each(|value| {
                if let Position::At(x, y) = value {
                    accu.insert(*key, (*x, *y));
                }
            });
            accu
        });

    let mut prev_len = coord.len();
    while !coord.contains_key(&main_key) {
        let ready = coord.keys().map(|x| x.clone()).collect::<HashSet<usize>>();
        let round = ready.iter().fold(HashSet::new(), |mut accu, key| {
            dependencies.get_mut(key).map(|v| {
                v.iter().filter(|other| *other != key).for_each(|other| {
                    instructions.get(other).map(|values| {
                        values.iter().for_each(|value| match value {
                            Position::Relative(dx, dy, k) => {
                                if k == key && !ready.contains(other) {
                                    let xy = coord.get(key).unwrap();
                                    coord.insert(*other, (xy.0 + dx, xy.1 + dy));
                                    accu.insert((*key, *other));
                                }
                            }
                            Position::Between(a, b) => {
                                if a == key || b == key {
                                    let av = coord.get(a);
                                    let bv = coord.get(b);
                                    let mv = coord.get(other);
                                    if av.is_some() && bv.is_some() && mv.is_none() {
                                        let x = av.unwrap().0 + bv.unwrap().0;
                                        let y = av.unwrap().1 + bv.unwrap().1;
                                        coord.insert(*other, (x / 2, y / 2));
                                        accu.insert((*key, *other));
                                    } else if av.is_none() && bv.is_some() && mv.is_some() {
                                        let x = 2 * mv.unwrap().0 - bv.unwrap().0;
                                        let y = 2 * mv.unwrap().1 - bv.unwrap().1;
                                        coord.insert(*a, (x, y));
                                        accu.insert((*key, *a));
                                    } else if av.is_some() && bv.is_none() && mv.is_some() {
                                        let x = 2 * mv.unwrap().0 - av.unwrap().0;
                                        let y = 2 * mv.unwrap().1 - av.unwrap().1;
                                        coord.insert(*b, (x, y));
                                        accu.insert((*key, *b));
                                    }
                                }
                            }
                            _ => (),
                        })
                    });
                })
            });
            accu
        });

        round.iter().for_each(|(a, b)| {
            dependencies.get_mut(a).map(|v| v.remove(b));
        });

        if coord.len() == prev_len {
            println!("No change");
            break;
        }
        prev_len = coord.len();
    }
    println!("Found: {}", coord.len());
    let xy = coord.get(&main_key).map(|x| *x);
    if xy.is_some() {
        return xy;
    }

    None
}

fn solution_a(input: &str) -> Option<(i32, i32)> {
    solution(input, "SHOVEL")
}

fn solution_b(input: &str) -> Option<(i32, i32)> {
    solution(input, "X")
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
        assert_eq!(solution_a(&data), Some((10185, 13797)));
    }

    #[test]
    fn test_solution_a() {
        let c = content().unwrap();
        assert_eq!(solution_a(&c), Some((17193, 13857)));
    }

    #[test]
    fn test_solution_b() {
        let c = content().unwrap();
        assert_eq!(solution_b(&c), Some((-1, 1)));
    }
}
