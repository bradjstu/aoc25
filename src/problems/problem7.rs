use crate::utils::files::get_lines;

pub fn part1() {
    let lines = get_lines("problems/7/input1");
    let mut last_line: Vec<bool> = Vec::new();
    let mut first: bool = true;
    let mut splits = 0;
    for line in lines {
        if first {
            first = false;
            let mut beams = Vec::new();
            for char in line.chars() {
                match char {
                    'S' => beams.push(true),
                    '.' => beams.push(false),
                    _ => panic!(),
                }
            }
            last_line = beams;
        } else {
            let mut beams = vec![false; line.len()];
            for (i, (char, last_beam)) in line.chars().zip(last_line.clone()).enumerate() {
                if last_beam {
                    match char {
                        '.' => {
                            beams[i] = true;
                        }
                        '^' => {
                            splits += 1;
                            if i > 0 {
                                beams[i - 1] = true;
                            }
                            beams[i] = false;
                            if i < line.len() - 1 {
                                beams[i + 1] = true;
                            }
                        }
                        _ => panic!(),
                    }
                }
            }
            last_line = beams;
        }
    }
    println!("{}", splits);
}

pub fn part2() {
    let lines = get_lines("problems/7/input1");
    let grid: Vec<Vec<char>> = lines.iter().map(|a| a.chars().collect()).collect();
    if let Some(pos) = lines.first().unwrap().chars().position(|c| match c {
        'S' => true,
        '.' => false,
        _ => panic!(),
    }) {
        let mut memo: Vec<Vec<usize>> = vec![vec![0; grid[0].len()]; grid.len()];
        let splits = dfs(&grid, &mut memo, pos, 1);
        println!("{}", splits);
    } else {
        panic!()
    }
}

fn dfs(lines: &Vec<Vec<char>>, memo: &mut Vec<Vec<usize>>, x: usize, y: usize) -> usize {
    if y == lines.len() {
        return 1;
    }
    let m = memo[y][x];
    if m > 0 {
        return m;
    }
    let c = lines[y][x];
    match c {
        '.' => {
            let splits = dfs(lines, memo, x, y + 1);
            memo[y][x] = splits;
            return splits;
        }
        '^' => {
            let mut total = 0;
            if x > 0 {
                total += dfs(lines, memo, x - 1, y + 1);
            }
            if x < lines[0].len() - 1 {
                total += dfs(lines, memo, x + 1, y + 1);
            }
            memo[y][x] = total;
            return total;
        }
        _ => panic!(),
    }
}
