use crate::utils::files::get_lines;

pub fn part1() {
    let lines = get_lines("problems/3/input1");
    let mut count = 0;
    for line in lines {
        count += max_joltage(&line);
    }
    println!("{}", count);
}

fn max_joltage(line: &str) -> u32 {
    let nums: Vec<u32> = line.chars().map(|a| a.to_digit(10).unwrap()).collect();
    let mut first = 0;
    let mut second = 0;
    let mut next = 0;
    for num in nums {
        if first < next {
            first = next;
            second = 0;
        } else if second < next {
            second = next;
        }
        next = num;
    }
    if second < next {
        second = next;
    }
    first * 10 + second
}

pub fn part2() {
    let lines = get_lines("problems/3/input1");
    let mut count = 0;
    for line in lines {
        count += max_joltage12(&line);
    }
    println!("{}", count);
}

fn max_joltage12(line: &str) -> usize {
    let nums: Vec<u32> = line.chars().map(|a| a.to_digit(10).unwrap()).collect();
    let mut jolt: [u32; 12] = [0; 12];
    for (i, num) in nums.iter().enumerate() {
        let start: usize = (12 as usize).saturating_sub(nums.len() - i);
        for index in start..jolt.len() {
            if *num > jolt[index] {
                jolt[index] = *num;
                remaining_to_zero(index, &mut jolt);
                break;
            }
        }
    }
    let mut count = 0;
    for i in 0..jolt.len() {
        count += (jolt[i] as usize) * (10 as usize).pow((jolt.len() - i - 1) as u32);
    }
    count
}

fn remaining_to_zero(index: usize, arr: &mut [u32; 12]) {
    for i in (index + 1)..arr.len() {
        arr[i] = 0;
    }
}
