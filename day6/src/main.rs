use std::{
    collections::{HashMap, HashSet},
    convert::Infallible,
    str::FromStr,
};

use pathfinding::matrix::Matrix;

#[derive(Debug)]
struct Puzzle {
    nets: HashMap<usize, Vec<usize>>,
    corners: HashSet<usize>,
    borders: HashSet<usize>,
    matrix: Option<Matrix<usize>>,
}

impl FromStr for Puzzle {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut nets: HashMap<usize, Vec<usize>> = HashMap::new();
        for l in s.lines() {
            let (left, right) = l.split_once('-').unwrap();
            let id_left = left.parse::<usize>().unwrap();
            for r in right.split(',') {
                let id_right = r.parse::<usize>().unwrap();
                nets.entry(id_left).or_default().push(id_right);
                nets.entry(id_right).or_default().push(id_left);
            }
        }

        let corners = nets
            .iter()
            .filter_map(|(id, links)| (links.len() == 2).then_some(*id))
            .collect::<HashSet<_>>();
        let borders = nets
            .iter()
            .filter_map(|(id, links)| (links.len() == 3).then_some(*id))
            .collect::<HashSet<_>>();

        Ok(Puzzle {
            nets,
            corners,
            borders,
            matrix: None,
        })
    }
}

impl Puzzle {
    fn build_matrix(&mut self) {
        let mut line: Vec<usize> = Vec::new();
        let mut visited: HashSet<usize> = HashSet::new();
        let corner = *self.corners.iter().next().unwrap();
        line.push(corner);

        let mut prev = corner;

        loop {
            if let Some(node) = self
                .nets
                .get(&prev)
                .unwrap()
                .iter()
                .find(|id| self.borders.contains(*id) && !line.contains(*id))
            {
                line.push(*node);
                prev = *node;
                continue;
            }

            let node = *self
                .nets
                .get(&prev)
                .unwrap()
                .iter()
                .find(|id| self.corners.contains(*id))
                .unwrap();

            line.push(node);
            break;
        }

        let columns = line.len();
        let rows = self.nets.len() / columns;
        let mut matrix = Matrix::new(rows, columns, 0);

        for (i, id) in line.into_iter().enumerate() {
            matrix[(0, i)] = id;
            visited.insert(id);
        }

        for r in 1..rows {
            for c in 0..columns {
                let node = *self
                    .nets
                    .get(&matrix[(r - 1, c)])
                    .unwrap()
                    .iter()
                    .find(|id| !visited.contains(*id))
                    .unwrap();
                matrix[(r, c)] = node;
                visited.insert(node);
            }
        }

        self.matrix = Some(matrix);
    }
}

fn part1(puzzle: &Puzzle) -> usize {
    let r = puzzle.matrix.as_ref().unwrap().rows / 2;
    let c = puzzle.matrix.as_ref().unwrap().columns / 2;

    *puzzle.matrix.as_ref().unwrap().get((r, c)).unwrap()
}

fn check(matrix: &Matrix<usize>) -> Option<(usize, usize)> {
    let mut c1 = None;
    let mut c2 = None;
    let mut c3 = None;
    let mut c2026 = None;

    for ((r, c), id) in matrix.items() {
        if *id == 1 {
            c1 = Some((r, c));
        }
        if *id == 2 {
            c2 = Some((r, c));
        }
        if *id == 3 {
            c3 = Some((r, c));
        }
        if *id == 2026 {
            c2026 = Some((r, c));
        }
    }

    let c1 = c1.unwrap();
    let c2 = c2.unwrap();
    let c3 = c3.unwrap();
    let c2026 = c2026.unwrap();

    let c1_off = (47 - c1.0 as isize, 30 - c1.1 as isize);
    let c2_off = (29 - c2.0 as isize, 59 - c2.1 as isize);
    let c3_off = (56 - c3.0 as isize, 35 - c3.1 as isize);

    if c1_off == c2_off && c2_off == c3_off {
        Some((
            (c2026.0 as isize + c1_off.0) as usize,
            (c2026.1 as isize + c1_off.1) as usize,
        ))
    } else {
        None
    }
}

fn part2(puzzle: &Puzzle) -> (usize, usize) {
    let mut matrix = puzzle.matrix.clone().unwrap();

    if let Some(c) = check(&matrix) {
        return c;
    }

    matrix.rotate_cw(1);

    if let Some(c) = check(&matrix) {
        return c;
    }

    matrix.rotate_cw(1);

    if let Some(c) = check(&matrix) {
        return c;
    }

    matrix.rotate_cw(1);

    if let Some(c) = check(&matrix) {
        return c;
    }

    matrix.flip_lr();

    if let Some(c) = check(&matrix) {
        return c;
    }

    matrix.rotate_cw(1);

    if let Some(c) = check(&matrix) {
        return c;
    }

    matrix.rotate_cw(1);

    if let Some(c) = check(&matrix) {
        return c;
    }

    matrix.rotate_cw(1);

    if let Some(c) = check(&matrix) {
        return c;
    }

    panic!()
}

fn main() {
    let input = include_str!("../input");
    let mut puzzle = input.parse::<Puzzle>().unwrap();
    puzzle.build_matrix();
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {:?}", part2(&puzzle));
}
