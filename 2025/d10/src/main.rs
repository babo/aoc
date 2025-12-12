use std::fs::read_to_string;

fn content() -> Option<String> {
    read_to_string("./input").ok()
}

type State = u32;

struct Machine {
    goal: State,
    buttons: Vec<u32>,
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

        Machine { goal, buttons }
    }

    fn steps(&self, state: State, step: usize) -> usize {
        if step > 10 {
            //println!("Over!");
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
    /*{
        let state = state as u8;
        let btn = btn as u8;
        println!(
            "{} {} => {:0b} {:b} {:0b}",
            state,
            btn,
            state & !btn,
            ((state & btn) & btn),
            (state & !btn) | (!(state & btn) & btn)
        );
    }*/
    (state & !btn) | (!(state & btn) & btn)
}

fn solve_a(line: &str) -> usize {
    println!("{line}");
    let m = Machine::new(line);
    let r = m.steps(0u32, 1);
    println!("{r}");
    r
}

fn solve_b(_line: &str) -> usize {
    0
}

fn solution_a(input: &str) -> Option<usize> {
    Some(input.lines().map(|x| solve_a(x.trim())).sum::<usize>())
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
        assert_eq!(solution_b(&data), Some(0));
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
}
