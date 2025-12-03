use std::{
    fs::File,
    io::{BufReader, Read},
};

pub fn part1() {
    let layout: Vec<Vec<bool>> = Vec::new();
    let grid = read_to_vecs("problems/4/input1");
    // let grid = read_to_vecs("problems/4/input2");
    let ilen = grid.first().unwrap().len();
    let jlen = grid.len();
    let mut count = vec![vec![0; ilen]; jlen];
    for i in 0..ilen {
        for j in 0..jlen {
            if grid[i][j] {
                add_occupied(&mut count, i, j, ilen - 1, jlen - 1);
            }
        }
    }
    let mut total = 0;
    for i in 0..ilen {
        for j in 0..jlen {
            if grid[i][j] && count[i][j] < 4 {
                total += 1;
            }
        }
    }
    println!("{}", total);
}

fn read_to_vecs(path: &str) -> Vec<Vec<bool>> {
    let f = File::open(path);
    match f {
        Ok(file) => {
            let mut reader = BufReader::new(file);
            let mut buf = Vec::new();
            reader.read_to_end(&mut buf).ok();

            let mut rows: Vec<Vec<bool>> = Vec::new();
            let mut row: Vec<bool> = Vec::new();
            for char in buf {
                match char {
                    b'\n' => {
                        rows.push(row);
                        row = Vec::new();
                    }
                    b'@' => row.push(true),
                    b'.' => row.push(false),
                    _ => {}
                }
            }
            rows
        }
        Err(e) => panic!("{}", e),
    }
}

fn add_occupied(count: &mut Vec<Vec<usize>>, i: usize, j: usize, imax: usize, jmax: usize) {
    if i > 0 {
        if j > 0 {
            count[i - 1][j - 1] += 1;
        }
        if j < jmax {
            count[i - 1][j + 1] += 1;
        }
        count[i - 1][j] += 1;
    }
    if i < imax {
        if j > 0 {
            count[i + 1][j - 1] += 1;
        }
        if j < jmax {
            count[i + 1][j + 1] += 1;
        }
        count[i + 1][j] += 1;
    }
    if j > 0 {
        count[i][j - 1] += 1;
    }
    if j < jmax {
        count[i][j + 1] += 1;
    }
}

pub fn part2() {
    let layout: Vec<Vec<bool>> = Vec::new();
    let mut grid = read_to_vecs("problems/4/input1");
    // let mut grid = read_to_vecs("problems/4/input2");
    let ilen = grid.first().unwrap().len();
    let jlen = grid.len();

    let mut removed = 1;
    let mut total = 0;
    while removed > 0 {
        let mut count = vec![vec![0; ilen]; jlen];
        removed = 0;

        for i in 0..ilen {
            for j in 0..jlen {
                if grid[i][j] {
                    add_occupied(&mut count, i, j, ilen - 1, jlen - 1);
                }
            }
        }
        for i in 0..ilen {
            for j in 0..jlen {
                if grid[i][j] && count[i][j] < 4 {
                    removed += 1;
                    grid[i][j] = false;
                }
            }
        }
        total += removed;
    }
    println!("{}", total);
}
