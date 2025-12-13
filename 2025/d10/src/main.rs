use std::collections::HashSet;
use std::fs::read_to_string;

fn content() -> Option<String> {
    read_to_string("./input").ok()
}

type State = u32;

struct Machine {
    goal: State,
    buttons: Vec<u32>,
    joltage: Vec<u32>,
}

impl Machine {
    fn new(line: &str) -> Self {
        let parts = line.split_ascii_whitespace().collect::<Vec<&str>>();
        let goal = parts
            .first()
            .unwrap()
            .chars()
            .filter(|c| ".#".contains(*c))
            .enumerate()
            .fold(
                0u32,
                |acc, (i, x)| if x == '#' { acc | (1u32 << i) } else { acc },
            );
        let buttons = parts
            .iter()
            .filter(|x| x.starts_with('('))
            .map(|x| {
                x.strip_prefix('(')
                    .unwrap()
                    .strip_suffix(')')
                    .unwrap()
                    .split(',')
                    .fold(0u32, |acc, x| {
                        let i = x.parse::<u8>().unwrap();
                        acc | (1u32 << i)
                    })
            })
            .collect::<Vec<u32>>();

        let joltage = parts
            .iter()
            .last()
            .unwrap()
            .strip_prefix('{')
            .unwrap()
            .strip_suffix('}')
            .unwrap()
            .split(',')
            .map(|x| x.parse::<u32>().unwrap())
            .collect::<Vec<u32>>();
        Machine {
            goal,
            buttons,
            joltage,
        }
    }

    fn steps(&self, state: State, step: usize) -> usize {
        if step > 10 {
            return 1000;
        }
        let ns = self
            .buttons
            .iter()
            .map(|btn| apply(state, *btn))
            .collect::<Vec<State>>();
        if ns.iter().any(|a| *a == self.goal) {
            return step;
        }
        ns.iter().map(|s| self.steps(*s, step + 1)).min().unwrap()
    }
}

fn apply(state: State, btn: State) -> State {
    (state & !btn) | (!(state & btn) & btn)
}

fn solve_a(line: &str) -> usize {
    println!("{line}");
    let m = Machine::new(line);
    let r = m.steps(0u32, 1);
    println!("{r}");
    r
}

fn jolt(goal: &Vec<u32>, buttons: &Vec<HashSet<u32>>, step: usize) -> Option<usize> {
    // println!("{:?} {step}", goal);
    if goal.iter().max() == Some(&0u32) {
        return Some(step);
    }
    let fb = goal
        .iter()
        .enumerate()
        .filter(|(_, x)| **x == 0)
        .map(|(i, _)| i as u32)
        .collect::<HashSet<u32>>();
    let mini = *goal.iter().filter(|x| **x > 0).min_by_key(|x| **x).unwrap();
    let zero = goal
        .iter()
        .enumerate()
        .filter(|(_, x)| *x == &mini)
        .map(|(i, _)| i as u32)
        .collect::<HashSet<u32>>();
    let choose = buttons
        .iter()
        .enumerate()
        .filter(|(_, b)| {
            let b1 = (*b).is_disjoint(&fb);
            let b2 = (*b).is_disjoint(&zero);
            b1 && !b2
        })
        .map(|(i, _)| i)
        .collect::<Vec<usize>>();
    if choose.is_empty() {
        return None;
    }

    let max_c = choose
        .iter()
        .map(|i| {
            *buttons
                .get(*i)
                .unwrap()
                .iter()
                .map(|x| goal.get(*x as usize).unwrap())
                .min()
                .unwrap()
        })
        .collect::<Vec<u32>>();

    let rsv = choose.iter().fold(None, |acc, b| {
        let c = buttons.get(*b).unwrap();
        let g = goal
            .clone()
            .iter()
            .enumerate()
            .map(|(i, x)| {
                if c.contains(&(i as u32)) {
                    *x - mini
                } else {
                    *x
                }
            })
            .collect::<Vec<u32>>();
        let r = jolt(&g, buttons, step + mini as usize);
        if acc.is_none() {
            r
        } else if r.is_some() {
            Some(r.unwrap().min(acc.unwrap()))
        } else {
            acc
        }
    });
    rsv
}

fn solve_b(line: &str) -> usize {
    let m = Machine::new(line);
    let buttons = m.buttons.iter().fold(Vec::new(), |mut acc, b| {
        let n = (0..16).fold(HashSet::<u32>::new(), |mut btns, x| {
            if b & (1 << x) != 0 {
                btns.insert(x);
            }
            btns
        });
        acc.push(n);
        acc
    });
    let d = jolt(&m.joltage, &buttons, 0);
    if d.is_some() {
        return d.unwrap();
    }

    println!("{line}");
    0
}

fn solution_a(input: &str) -> Option<usize> {
    Some(input.lines().map(|x| solve_a(x.trim())).sum::<usize>())
}

fn solution_b(input: &str) -> Option<usize> {
    Some(
        input
            .lines()
            .enumerate()
            .map(|(i, x)| {
                print!("{i} ");
                let r = solve_b(x.trim());
                if r != 0 {
                    println!("-> {r}");
                }
                r
            })
            .sum::<usize>(),
    )
}

fn main() {
    let c = content().unwrap();

    let b = solution_b(&c);
    println!("Step B: {:?}", b);

    let a = solution_a(&c);
    println!("Step A: {:?}", a);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn simple() -> Option<String> {
        read_to_string("./simple.txt").ok()
    }

    #[test]
    fn test_apply() {
        assert_eq!(apply(0, 1), 1);
        assert_eq!(apply(1, 1), 0);
        assert_eq!(apply(0, 5), 5);
        assert_eq!(apply(7, 5), 2);
    }

    #[test]
    fn test_file_reading() {
        assert_ne!(content().is_none(), true);
    }

    #[test]
    fn test_simple_a() {
        let data = simple().unwrap();
        assert_eq!(solution_a(&data), Some(7));
    }

    #[test]
    fn test_simple_b() {
        let data = simple().unwrap();
        assert_eq!(solution_b(&data), Some(33));
    }

    #[test]
    fn test_solution_a() {
        let c = content().unwrap();
        let r = solution_a(&c).unwrap();
        assert_eq!(r, 409);
    }

    #[test]
    fn test_solution_b() {
        let c = content().unwrap();
        assert_eq!(solution_b(&c), Some(0));
    }

    #[test]
    fn test_long() {
        let c = read_to_string("./p4").unwrap();
        assert_eq!(solution_b(&c), Some(247));
    }

    #[test]
    fn test_a1() {
        let c = "[#...#..#.#] (0,5,6,8,9) (0,1,3,7,9) (1,2,4,5,6) (1,2,7) (2,3,7) (1,2,3,4,6) (4,6,7) (0,1,4,9) (4,7,9) (3,7,8,9) (0,1,9) (0,7,8,9) (1,5,6,7,8,9) {38,174,53,40,52,131,151,155,121,153}";
        assert_eq!(solution_b(&c), Some(67));
    }
}
