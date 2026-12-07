use std::collections::HashMap;
use std::collections::HashSet;
use std::fs::read_to_string;

#[derive(Debug)]
enum Position {
    At(i32, i32),
    Between(usize, usize),
    Relative(i32, i32, usize),
}

fn read_instructions(data: &str, look_for: &str) -> (HashMap<usize, Position>, usize) {
    let mut key_map: HashMap<&str, usize> = HashMap::new();
    let (done, _) = data.trim().lines().filter(|x| !x.trim().is_empty()).fold(
        (HashMap::new(), &mut key_map),
        |(mut accu, keys), line| {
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
                accu.insert(key, val);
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
                accu.insert(key, Position::Relative(xy.0, xy.1, other));
                accu.insert(other, Position::Relative(-xy.0, -xy.1, key));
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
                accu.insert(key, val);
            };
            (accu, keys)
        },
    );
    /*
        let archie: HashMap<(usize, usize), HashSet<usize>> =
            done.iter().fold(HashMap::new(), |mut accu, (k, v)| {
                if let Position::Between(a, b) = v {
                    accu.entry((*a, *k)).or_insert(HashSet::new()).insert(*b);
                    accu.entry((*b, *k)).or_insert(HashSet::new()).insert(*a);
                }
                accu
            });
        archie.values().filter(|s| s.len() > 1).for_each(|s| {
            let v = s.iter().collect::<Vec<&usize>>();
            println!("Duplo: {:?}", v);
        });
    */
    /*
    key_map
        .iter()
        .filter(|(_, k)| !done.contains_key(k))
        .for_each(|(k, i)| {
            println!("{k}");
        });
        */
    println!("Key map: {:?} {}", &key_map.len(), done.len());
    (done, *key_map.get(look_for).unwrap())
}

fn content() -> Option<String> {
    read_to_string("./input").ok()
}

fn solution(input: &str, look_for: &str) -> Option<(i32, i32)> {
    let (inst, main_key) = read_instructions(input, look_for);
    //println!("{:?}", inst);
    let mut deps: HashMap<usize, HashSet<usize>> =
        inst.iter().fold(HashMap::new(), |mut accu, item| {
            let key = *item.0;
            match item.1 {
                Position::At(_, _) => (),
                Position::Relative(_, _, from) => {
                    accu.entry(from.clone())
                        .or_insert_with(|| HashSet::new())
                        .insert(key);
                }
                Position::Between(a, b) => {
                    accu.entry(a.clone())
                        .or_insert_with(|| HashSet::new())
                        .insert(key);
                    accu.entry(b.clone())
                        .or_insert_with(|| HashSet::new())
                        .insert(key);
                }
            };
            accu
        });
    //println!("Deps: {:?}", deps.keys());
    let mut coord = inst.iter().fold(HashMap::new(), |mut accu, item| {
        if let Position::At(x, y) = *item.1 {
            accu.insert(item.0.clone(), (x, y));
        }
        accu
    });

    deps.keys().filter(|k| !inst.contains_key(k)).for_each(|k| {
        inst.get(k).map(|v| {
            println!("{k} {:?}", v);
        });
        //coord.insert(*k, (0, 0));
    });

    let mut prev_len = coord.len();
    while !coord.contains_key(&main_key) {
        let ready = coord.keys().map(|x| x.clone()).collect::<HashSet<usize>>();
        let round = ready.iter().fold(HashSet::new(), |mut accu, key| {
            deps.get_mut(key).map(|v| {
                v.iter().for_each(|other| match inst.get(other).unwrap() {
                    Position::Relative(dx, dy, k) => {
                        assert!(k == key, "keys must match");
                        let xy = coord.get(key).unwrap();
                        coord.insert(*other, (xy.0 + dx, xy.1 + dy));
                        accu.insert((*key, *other));
                    }
                    Position::Between(a, b) => {
                        assert!(a == key || b == key, "One of the keys must match");
                        let av = coord.get(a);
                        let bv = coord.get(b);
                        if av.is_some() && bv.is_some() {
                            let x = av.unwrap().0 + bv.unwrap().0;
                            let y = av.unwrap().1 + bv.unwrap().1;
                            coord.insert(*other, (x / 2, y / 2));
                            accu.insert((*key, *other));
                        }
                    }
                    _ => unreachable!("should not happen"),
                })
            });
            accu
        });

        round.iter().for_each(|(a, b)| {
            deps.get_mut(a).map(|v| v.remove(b));
        });
        if coord.len() == prev_len {
            println!("No change");
            break;
        }
        prev_len = coord.len();
    }
    let xy = coord.get(&main_key).map(|x| *x);
    if xy.is_some() {
        return xy;
    }

    inst.iter().for_each(|(k, v)| {
        if let Position::Between(a, b) = v {
            let ka = coord.contains_key(a);
            let kb = coord.contains_key(b);
            if ka ^ kb {
                println!("Hound: {:?}", if ka { (a, b) } else { (b, a) },);
            }
        }
    });

    /*
    let mut points = coord.values().copied().collect::<Vec<_>>();
    points.sort_by_key(|xy| xy.1);
    let mut prev = None;
    for p in points.iter() {
        println!("{:?}", p);
        if prev.is_some() && prev.map(|x: &(i32, i32)| x.1) == Some(p.1) {
            println!("*****")
        }
        prev = Some(p);
    }
    */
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
