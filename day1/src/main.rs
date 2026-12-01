use std::collections::HashMap;

fn solve(puzzle: &[usize]) -> (usize, usize) {
    let mut occ: HashMap<usize, usize> = HashMap::new();
    puzzle.iter().for_each(|i| *occ.entry(*i).or_default() += 1);
    let mut occ = occ.into_iter().collect::<Vec<_>>();
    occ.sort_unstable_by_key(|o| o.1);
    let part2 = occ.iter().take(3).map(|o| o.0).product();
    let part1 = occ.iter().rev().take(3).map(|o| o.0).product();
    (part1, part2)
}

fn main() {
    let input = include_str!("../input");
    let puzzle = input
        .lines()
        .map(|l| l.parse::<usize>().unwrap())
        .collect::<Vec<_>>();

    println!("Res = {:?}", solve(&puzzle));
}
