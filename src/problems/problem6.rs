use std::str::Chars;

use crate::utils::files::get_lines;

enum Op {
    Add,
    Multiply,
}

pub fn part1() {
    let lines = get_lines("problems/6/input1");
    let mut calcs: Vec<Vec<usize>> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let ss = line.split_ascii_whitespace();
        if i == 0 {
            for num_str in ss {
                let mut calc: Vec<usize> = Vec::with_capacity(lines.len() - 1);
                calc.push(num_str.parse().unwrap());
                calcs.push(calc);
            }
        } else if i < lines.len() - 1 {
            for (calc, num) in calcs.iter_mut().zip(ss) {
                calc.push(num.parse().unwrap());
            }
        } else {
            let mut total = 0;
            for (calc, op) in calcs.iter().zip(ss) {
                match op {
                    "+" => {
                        let subtotal: usize = calc.iter().sum();
                        total += subtotal;
                        println!("{}", subtotal)
                    }
                    "*" => {
                        let subtotal: usize = calc.iter().product();
                        total += subtotal;
                        println!("{}", subtotal)
                    }
                    _ => panic!(),
                }
            }
            println!("{}", total)
        }
    }
}
pub fn part2() {
    let lines = get_lines("problems/6/input1");
    let length = lines.first().unwrap().len();
    let mut chars: Vec<Chars> = lines.iter().map(|a| a.chars()).collect();
    let mut total: usize = 0;

    let mut nums = Vec::new();
    let mut plus = false;
    for i in 0..=length {
        let mut num = 0;
        let mut all_blank = true;
        for line in &mut chars {
            if let Some(c) = line.next() {
                if c.is_whitespace() {
                } else if c.is_numeric() {
                    num = num * 10 + c.to_digit(10).unwrap() as usize;
                    all_blank = false;
                } else if c == '+' {
                    plus = true;
                    all_blank = false;
                } else if c == '*' {
                    plus = false;
                    all_blank = false;
                } else {
                    panic!();
                }
            };
        }
        if num > 0 {
            nums.push(num);
        } else if all_blank && nums.len() > 0 {
            let subtotal: usize = match plus {
                true => nums.iter().sum(),
                false => nums.iter().product(),
            };
            total += subtotal;
            nums = Vec::new();
        }
    }
    println!("{}", total);
}
