use std::{collections::HashSet, convert::Infallible, str::FromStr};

#[derive(Clone, Copy)]
enum Button {
    Value(u32),
    Mul(u32),
    Div(u32),
    Change(char, char),
    Oct,
    Bksp,
}

impl FromStr for Button {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut iter = s.chars().skip(1);
        let c = iter.next().unwrap();
        let cc = iter.next().unwrap();
        if c == 'o' {
            return Ok(Button::Oct);
        }
        if c == 'b' {
            return Ok(Button::Bksp);
        }
        if c == '*' {
            let a = cc.to_digit(10).unwrap();
            return Ok(Button::Mul(a));
        }
        if c == '/' {
            let a = cc.to_digit(10).unwrap();
            return Ok(Button::Div(a));
        }

        let a = c.to_digit(10).unwrap();
        if cc == ']' {
            return Ok(Button::Value(a));
        }
        iter.next().unwrap();
        let ccc = iter.next().unwrap();
        Ok(Button::Change(c, ccc))
    }
}

impl Button {
    fn apply(&self, val: u32) -> u32 {
        let new_val = match self {
            Button::Value(a) => val * 10 + *a,
            Button::Mul(a) => val * *a,
            Button::Div(a) => val / *a,
            Button::Change(a, b) => {
                let s = format!("{}", val);
                let n = s
                    .chars()
                    .map(|c| if c == *a { *b } else { c })
                    .collect::<String>();
                n.parse().unwrap()
            }
            Button::Oct => {
                let s = format!("{:o}", val);
                s.parse().unwrap()
            }
            Button::Bksp => val / 10,
        };

        if new_val <= 9999 {
            new_val
        } else {
            val
        }
    }

    fn apply_seq(buttons: &[Button], start: u32) -> u32 {
        buttons.iter().fold(start, |acc, b| b.apply(acc))
    }
}

fn part1(puzzle: &[Button]) -> u32 {
    let mut vals = HashSet::new();

    for b in puzzle {
        let seq = vec![*b];
        let r = Button::apply_seq(&seq, 0);
        vals.insert(r);
    }

    for i in 0..puzzle.len() {
        for j in 0..puzzle.len() {
            let seq = vec![puzzle[i], puzzle[j]];
            let r = Button::apply_seq(&seq, 0);
            vals.insert(r);
        }
    }

    for i in 0..puzzle.len() {
        for j in 0..puzzle.len() {
            for k in 0..puzzle.len() {
                let seq = vec![puzzle[i], puzzle[j], puzzle[k]];
                let r = Button::apply_seq(&seq, 0);
                vals.insert(r);
            }
        }
    }

    vals.into_iter().sum()
}

fn part2(puzzle: &[Button]) -> u32 {
    let mut vals = HashSet::new();
    let mut vals_to_visit = vec![0];

    while let Some(val) = vals_to_visit.pop() {
        if !vals.insert(val) {
            continue;
        }

        for b in puzzle {
            let seq = vec![*b];
            let r = Button::apply_seq(&seq, val);
            vals_to_visit.push(r);
        }
    }

    vals.into_iter().sum()
}

fn main() {
    let input = include_str!("../input");
    let puzzle = input
        .split_ascii_whitespace()
        .map(|s| s.parse::<Button>().unwrap())
        .collect::<Vec<_>>();

    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
