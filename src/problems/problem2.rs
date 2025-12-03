use std::ops::{Div, Rem};

use crate::utils::files::get_first_line;

pub fn part1() {
    let line = get_first_line("problems/2/input1");
    let mut count: usize = 0;
    let pairs = line.split(',');
    for pair in pairs {
        if let Some((first, last)) = pair.split_once('-') {
            let f: usize = first.trim().parse().unwrap();
            let l: usize = last.trim().parse().unwrap();
            for id in f..=l {
                if check_id_dup(&id.to_string()) {
                    count = count.strict_add(id);
                }
            }
        }
    }
    println!("{}", count)
}

fn check_id_dup(id: &str) -> bool {
    let (s, e) = id.split_at(id.len().div(2));
    s == e
}

pub fn part2() {
    let line = get_first_line("problems/2/input1");
    let mut count: usize = 0;
    let pairs = line.split(',');
    for pair in pairs {
        if let Some((first, last)) = pair.split_once('-') {
            let f: usize = first.trim().parse().unwrap();
            let l: usize = last.trim().parse().unwrap();
            for id in f..=l {
                if check_id_dup_2(&id.to_string()) {
                    count = count.strict_add(id);
                }
            }
        }
    }
    println!("{}", count);
}

fn check_id_dup_2(id: &str) -> bool {
    for i in 1..=id.len().div(2) {
        if id.len().rem(i) != 0 {
            continue;
        }
        let mut same = true;
        for j in 1..id.len().div(i) {
            let orig = id.split_at(i).0;
            let rem = id.split_at(j * i).1;
            if rem.len() == orig.len() {
                if orig != rem {
                    same = false;
                    break;
                }
            } else {
                let comp = rem.split_at(i).0;
                if orig != comp {
                    same = false;
                    break;
                }
            }
        }
        if same {
            return true;
        }
    }
    false
}
