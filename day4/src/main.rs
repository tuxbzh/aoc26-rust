fn try_solve(code: &str, len: usize) -> bool {
    let mut pat = code.chars().take(len).collect::<Vec<_>>();

    for (i, c) in code.char_indices().skip(len) {
        let pat_index = i % len;
        let pat_c = pat[pat_index];

        if pat_c == c || c == '?' {
            continue;
        }

        if pat_c == '?' {
            pat[pat_index] = c;
            continue;
        }

        return false;
    }

    true
}

fn solve(code: &str) -> usize {
    for l in 1..code.len() {
        if try_solve(code, l) {
            return l;
        }
    }
    code.len()
}

fn part1(input: &str) -> usize {
    input.lines().map(solve).sum()
}

fn part2(input: &str) -> usize {
    let s = input
        .chars()
        .filter(|c| !c.is_ascii_whitespace())
        .collect::<String>();
    part1(&s)
}

fn main() {
    let input = include_str!("../input");
    println!("Part 1 = {}", part1(input));
    println!("Part 2 = {}", part2(input));
}
