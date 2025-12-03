use std::{
    cmp::max,
    fs::File,
    io::{BufRead, BufReader},
};

fn get_inputs(path: &str) -> (Vec<(usize, usize)>, Vec<usize>) {
    let f = File::open(path);
    match f {
        Ok(file) => {
            let reader = BufReader::new(file);
            let mut ranges = Vec::new();
            let mut ids = Vec::new();
            let mut ranges_done = false;
            let mut count = 0;
            for line in reader.lines() {
                let l = line.unwrap();
                count += 1;
                if ranges_done {
                    let id = l.trim().parse().unwrap();
                    ids.push(id);
                } else {
                    if l.is_empty() {
                        ranges_done = true;
                    } else {
                        if let Some((first, last)) = l.split_once('-') {
                            let f: usize = first.trim().parse().unwrap();
                            let l: usize = last.trim().parse().unwrap();
                            ranges.push((f, l));
                        }
                    }
                }
            }
            (ranges, ids)
        }
        Err(e) => panic!("{}", e),
    }
}

pub fn part1() {
    let (ranges, ids) = get_inputs("problems/5/input1");
    let mut count = 0;
    for id in ids {
        if is_fresh(&ranges, id) {
            count += 1;
        }
    }
    println!("{}", count);
}

fn is_fresh(ranges: &Vec<(usize, usize)>, id: usize) -> bool {
    for (start, end) in ranges {
        if *start <= id && *end >= id {
            return true;
        }
    }
    false
}

pub fn part2() {
    let (mut ranges, _) = get_inputs("problems/5/input1");
    let mut joined: Vec<(usize, usize)> = Vec::new();
    ranges.sort_by(|a, b| (a.0).cmp(&b.0));
    let mut last: (usize, usize) = ranges.first().unwrap().clone();
    for (start, end) in ranges {
        if start > last.1 {
            joined.push(last);
            last = (start, end);
        } else {
            last = (last.0, max(last.1, end));
        }
    }
    joined.push(last);
    let mut count = 0;
    for (start, end) in joined {
        count += end - start + 1;
    }
    println!("{}", count);
}
