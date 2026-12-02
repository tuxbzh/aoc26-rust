use std::collections::HashMap;

fn part2(puzzle: &[usize]) -> usize {
    let mut steps: HashMap<usize, usize> = HashMap::new();
    puzzle
        .iter()
        .for_each(|w| *steps.entry(*w).or_default() += 1);

    let mut current_pos = 0;
    let mut distance = 0;
    let mut remaining = puzzle.len();

    loop {
        let mut dis = 6;
        loop {
            let next_pos = (current_pos + dis) % 6;
            if steps.contains_key(&next_pos) && *steps.get(&next_pos).unwrap() > 0 {
                *steps.get_mut(&next_pos).unwrap() -= 1;
                distance += dis;
                current_pos = next_pos;
                remaining -= 1;
                break;
            }
            dis -= 1;
        }
        if remaining == 0 {
            break;
        }
    }

    distance
}

fn part1(puzzle: &[usize]) -> usize {
    let mut current_pos = 0;
    let mut distance = 0;

    for w in puzzle {
        if *w > current_pos {
            distance += *w - current_pos;
        } else {
            distance += 6 - current_pos + *w;
        }
        current_pos = *w;
    }

    distance
}

fn main() {
    let input = include_str!("../input");
    let puzzle = input
        .trim()
        .chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        })
        .collect::<Vec<_>>();

    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
