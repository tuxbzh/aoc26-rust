use pathfinding::matrix::Matrix;

fn part1(puzzle: &Matrix<char>) -> usize {
    let mut res = 0;
    for start_r in 0..puzzle.rows {
        for start_c in 0..puzzle.columns {
            if puzzle[(start_r, start_c)] != '#' {
                continue;
            }

            for c in (start_c + 1)..puzzle.columns {
                if puzzle[(start_r, c)] != '#' {
                    continue;
                }

                let d = c - start_c;
                let r = start_r + d;
                if r >= puzzle.rows {
                    continue;
                }

                if puzzle[(r, start_c)] != '#' || puzzle[(r, c)] != '#' {
                    continue;
                }
                res += 1;
            }
        }
    }
    res
}

fn part2(puzzle: &Matrix<char>) -> usize {
    let mut res = 0;
    for start_r in 0..puzzle.rows {
        for start_c in 0..puzzle.columns {
            if puzzle[(start_r, start_c)] != '#' {
                continue;
            }

            for r in start_r..puzzle.rows {
                for c in (start_c + 1)..puzzle.columns {
                    if puzzle[(r, c)] != '#' {
                        continue;
                    }

                    let dr = r - start_r;
                    let dc = c - start_c;

                    let r1 = start_r as isize + dc as isize;
                    let c1 = start_c as isize - dr as isize;

                    let r2 = r1 + dr as isize;
                    let c2 = c1 + dc as isize;

                    if r1 < 0
                        || r2 < 0
                        || r1 >= puzzle.rows as isize
                        || r2 >= puzzle.rows as isize
                        || c1 < 0
                        || c2 < 0
                        || c1 >= puzzle.columns as isize
                        || c2 >= puzzle.columns as isize
                    {
                        continue;
                    }

                    if puzzle[(r1 as usize, c1 as usize)] == '#'
                        && puzzle[(r2 as usize, c2 as usize)] == '#'
                    {
                        res += 1;
                    }
                }
            }
        }
    }
    res
}

fn main() {
    let input = include_str!("../input");
    let puzzle = Matrix::from_rows(input.lines().map(|l| l.chars())).unwrap();
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
