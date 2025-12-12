use itertools::Itertools;
use rand::rng;
use rand::seq::SliceRandom;
use std::{collections::HashSet, fs::read_to_string};

fn content() -> Option<String> {
    read_to_string("./input").ok()
}

struct Presents {
    shapes: Vec<Vec<String>>,
    empty: Vec<usize>,
    regions: Vec<String>,
}

impl Presents {
    fn new(input: &str) -> Self {
        let mut shapes: Vec<Vec<String>> = Vec::new();
        let mut empty: Vec<usize> = Vec::new();
        let mut regions: Vec<String> = Vec::new();

        input.lines().fold(String::new(), |acc, line| {
            if line.trim().is_empty() && !acc.is_empty() {
                shapes.push(transform(acc.as_str()));
                empty.push(acc.as_str().chars().filter(|x| *x == '.').count());
                return String::new();
            }
            if line.contains('#') {
                return acc + line.trim();
            }
            if line.contains('x') {
                regions.push(line.trim().to_string());
            }
            acc
        });
        Presents {
            shapes,
            empty,
            regions,
        }
    }

    fn place(
        &self,
        (w, h): (usize, usize),
        place: &str,
        wishlist: &Vec<usize>,
        wasted: usize,
    ) -> bool {
        if wishlist.is_empty() {
            return true;
        }
        let mut wishlist = wishlist.clone();
        let shpi = wishlist.pop().unwrap();
        let shps = &self.shapes[shpi];
        /*
                for i in 0..h {
                    println!("{}", place.get((i * w)..(i + 1) * w).unwrap());
                }
                println!();
        */
        let pos = |(x, y): (usize, usize)| y * w + x;

        for v in 0..shps.len() {
            let shp = shps.get(v).unwrap();
            for x in 0..=w - 3 {
                'nxt: for y in 0..=h - 3 {
                    let mut vp = Vec::from_iter(place.chars());
                    for i in 0..3 {
                        for j in 0..3 {
                            let p1 = j * 3 + i;
                            let p2 = pos((x + i, y + j));
                            if shp.get(p1..p1 + 1) == Some("#") {
                                if place.get(p2..p2 + 1) == Some("#") {
                                    continue 'nxt;
                                }
                                vp.get_mut(p2).map(|s| *s = '#');
                            }
                        }
                    }
                    let np: String = vp.iter().collect();
                    if self.place((w, h), np.as_str(), &wishlist, wasted) {
                        return true;
                    }
                }
            }
        }
        false
    }
}

fn transform(shape: &str) -> Vec<String> {
    let mut rtv: HashSet<String> = HashSet::new();
    let flip1 = [3usize, 2, 1, 6, 5, 4, 9, 8, 7]
        .iter()
        .fold(String::new(), |acc, x| {
            acc + shape.get((x - 1)..*x).unwrap()
        });
    let flip2 = [7usize, 8, 9, 4, 5, 6, 1, 2, 3]
        .iter()
        .fold(String::new(), |acc, x| {
            acc + shape.get((x - 1)..*x).unwrap()
        });

    let rot1 = |s: &str| -> String {
        [3usize, 6, 9, 2, 5, 8, 1, 4, 7]
            .iter()
            .fold(String::new(), |acc, x| acc + s.get((x - 1)..*x).unwrap())
    };
    let rot2 = |s: &str| -> String {
        [9usize, 8, 7, 6, 5, 4, 3, 2, 1]
            .iter()
            .fold(String::new(), |acc, x| acc + s.get((x - 1)..*x).unwrap())
    };
    let rot3 = |s: &str| -> String {
        [7usize, 4, 1, 8, 5, 2, 9, 6, 3]
            .iter()
            .fold(String::new(), |acc, x| acc + s.get((x - 1)..*x).unwrap())
    };

    rtv.insert(shape.to_string());
    rtv.insert(flip1.clone());
    rtv.insert(flip2.clone());

    rtv.insert(rot1(shape));
    rtv.insert(rot2(shape));
    rtv.insert(rot3(shape));

    rtv.insert(rot1(flip1.as_str()));
    rtv.insert(rot2(flip1.as_str()));
    rtv.insert(rot3(flip1.as_str()));

    rtv.insert(rot1(flip2.as_str()));
    rtv.insert(rot2(flip2.as_str()));
    rtv.insert(rot3(flip2.as_str()));

    Vec::<String>::from_iter(rtv.iter().map(|x| x.clone()))
}

fn solve_a(presents: &Presents, line: &str) -> bool {
    let parts = line.split(": ").collect_tuple::<(&str, &str)>().unwrap();
    let wh = parts
        .0
        .split('x')
        .map(|x| x.parse::<usize>().unwrap())
        .collect_tuple::<(usize, usize)>()
        .unwrap();
    let mut quant = parts
        .1
        .split_ascii_whitespace()
        .map(|x| x.parse::<usize>().unwrap())
        .enumerate()
        .filter(|(_, x)| *x != 0)
        .map(|(i, n)| Vec::<usize>::from_iter((0..n).map(|_| i)))
        .flatten()
        .collect::<Vec<usize>>();

    let empty: usize = quant.iter().map(|x| presents.empty.get(*x).unwrap()).sum();
    if quant.len() * 9 - empty > wh.0 * wh.1 {
        return false;
    }
    let mut r = rng();
    quant.shuffle(&mut r);

    let place = String::from_iter((0..(wh.0 * wh.1)).map(|_| '.'));
    presents.place(wh, place.as_str(), &quant, 0)
}

fn solve_b(_line: &str) -> usize {
    0
}

fn solution_a(input: &str) -> Option<usize> {
    let presents = Presents::new(input);

    Some(
        presents
            .regions
            .iter()
            .map(|region| if solve_a(&presents, region) { 1 } else { 0 })
            .sum::<usize>(),
    )
}

fn solution_b(input: &str) -> Option<usize> {
    Some(input.lines().map(|x| solve_b(x.trim())).sum::<usize>())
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
    fn test_transform() {
        let shape = "123456789";
        let res = transform(shape);
        res.iter().for_each(|shape| {
            println!("{}", shape.get(0..3).unwrap());
            println!("{}", shape.get(3..6).unwrap());
            println!("{}", shape.get(6..9).unwrap());
            println!("...");
        });
        assert_eq!(res.len(), 8);
    }

    #[test]
    fn test_file_reading() {
        assert_ne!(content().is_none(), true);
    }

    #[test]
    fn test_simple_a() {
        let data = simple().unwrap();
        assert_eq!(solution_a(&data), Some(2));
    }

    #[test]
    fn test_simple_b() {
        let data = simple().unwrap();
        assert_eq!(solution_b(&data), Some(0));
    }

    #[test]
    fn test_solution_a() {
        let c = content().unwrap();
        assert_eq!(solution_a(&c), Some(460));
    }

    #[test]
    fn test_solution_b() {
        let c = content().unwrap();
        assert_eq!(solution_b(&c), Some(0));
    }
}
