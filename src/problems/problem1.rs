use std::ops::{Div, Rem};

use crate::utils::files::get_lines;

pub fn part1() {
    let lines = get_lines("problems/1/input1");
    let mut dial = 50;
    let mut count = 0;
    for line in lines {
        (dial, count) = rotate(dial, parse_rotation(&line), count);
    }
    println!("{}", count);
}

fn parse_rotation(rotation: &str) -> i32 {
    let (dir, amount) = rotation.split_at(1);
    match dir {
        "L" => -amount.parse::<i32>().unwrap(),
        "R" => amount.parse::<i32>().unwrap(),
        _ => panic!(),
    }
}

fn rotate(dial: i32, rotation: i32, count: i32) -> (i32, i32) {
    let new_dial = (dial + rotation).rem(100);
    if new_dial == 0 {
        (0, count + 1)
    } else {
        (new_dial, count)
    }
}

pub fn part2() {
    let lines = get_lines("problems/1/input1");
    let mut dial = 50;
    let mut count = 0;
    for line in lines {
        (dial, count) = rotate2(dial, parse_rotation(&line), count);
    }
    println!("{}", count);
}

fn rotate2(dial: i32, rotation: i32, count: i32) -> (i32, i32) {
    let c = rotation.div(100).abs();
    let rr = rotation.rem(100);
    let new_dial = dial + rr;

    let nc: i32 = if dial == 0 { count + c } else { count + c + 1 };

    if new_dial > 99 {
        (new_dial - 100, nc)
    } else if new_dial < 0 {
        (new_dial + 100, nc)
    } else if new_dial == 0 {
        (0, nc)
    } else {
        (new_dial, count + c)
    }
}
