use std::{
    cmp::min,
    collections::{HashMap, HashSet, VecDeque},
    ops::Div,
};

use crate::utils::files::get_lines;

#[derive(Debug, Clone)]
struct Machine {
    lights: Vec<bool>,
    buttons: Vec<Vec<usize>>,
    joltage: Vec<usize>,
}

impl Machine {
    fn from_line(line: &String) -> Machine {
        let mut ss = line.split_ascii_whitespace();
        let light_str = ss.next().unwrap();
        let lights: Vec<bool> = light_str
            .chars()
            .filter_map(|c| match c {
                '.' => Some(false),
                '#' => Some(true),
                _ => None,
            })
            .collect();
        let jolt_str = ss.next_back().unwrap();
        let joltage = jolt_str
            .trim_start_matches('{')
            .trim_end_matches('}')
            .split(',')
            .map(|j| j.parse().unwrap())
            .collect();
        let mut buttons: Vec<Vec<usize>> = Vec::new();
        for s in ss {
            let button = s
                .trim_start_matches('(')
                .trim_end_matches(')')
                .split(',')
                .map(|j| j.parse().unwrap())
                .collect();
            buttons.push(button);
        }
        Machine {
            lights,
            buttons,
            joltage,
        }
    }
}

pub fn part1() {
    let lines = get_lines("problems/10/input1");
    let machines: Vec<Machine> = lines.iter().map(Machine::from_line).collect();
    let mut total = 0;
    for machine in machines {
        total += bfs(&machine);
    }
    println!("{}", total);
}

fn bfs(machine: &Machine) -> usize {
    let mut queue: VecDeque<(Vec<bool>, usize)> = VecDeque::new();
    let mut memo: HashSet<Vec<bool>> = HashSet::new();
    queue.push_back((vec![false; machine.lights.len()], 0));

    while !queue.is_empty() {
        if let Some((lights, count)) = queue.pop_front() {
            if memo.contains(&lights) {
                continue;
            } else {
                memo.insert(lights.clone());
            }

            for press in &machine.buttons {
                let new_lights = press_button(&lights, press);
                if machine.lights == new_lights {
                    return count + 1;
                }
                queue.push_back((new_lights, count + 1));
            }
        }
    }
    panic!();
}

fn press_button(lights: &Vec<bool>, button: &Vec<usize>) -> Vec<bool> {
    let mut new_lights = lights.clone();
    for switch in button {
        new_lights[*switch] = !new_lights[*switch];
    }
    new_lights
}

fn press_button_mut(lights: &mut Vec<bool>, button: &Vec<usize>) {
    for switch in button {
        lights[*switch] = !lights[*switch];
    }
}

pub fn part2() {
    let lines = get_lines("problems/10/input1");
    let machines: Vec<Machine> = lines.iter().map(Machine::from_line).collect();

    let mut total = 0;
    for machine in machines {
        let possible: HashMap<Vec<bool>, Vec<Vec<usize>>> = all_patterns(&machine);
        if let Some(result) = min_pressed(&machine, &possible, &machine.joltage) {
            println!("{}", result);
            total += result;
        } else {
            panic!()
        }
    }
    println!("{}", total);
}

fn min_pressed(
    machine: &Machine,
    possible: &HashMap<Vec<bool>, Vec<Vec<usize>>>,
    target: &Vec<usize>,
) -> Option<usize> {
    if target.iter().all(|a| *a == 0) {
        return Some(0);
    }

    let pattern: Vec<bool> = target.iter().map(|a| a % 2 == 1).collect();
    let mut result: Option<usize> = None;
    if let Some(possibilities) = possible.get(&pattern) {
        for presses in possibilities {
            if let Some(next) = sub_buttons(machine, presses, target.clone()) {
                let half: Vec<usize> = next.iter().map(|a| a.div(2)).collect();
                if let Some(half_min_pressed) = min_pressed(machine, possible, &half) {
                    let min_pressed = 2 * half_min_pressed + presses.len();
                    result = match result {
                        Some(current) => Some(min(current, min_pressed)),
                        None => Some(min_pressed),
                    }
                }
            } else {
                continue;
            }
        }
    }
    result
}

fn sub_buttons(
    machine: &Machine,
    presses: &Vec<usize>,
    mut current: Vec<usize>,
) -> Option<Vec<usize>> {
    for press in presses {
        let joltages = &machine.buttons[*press];
        for joltage in joltages {
            if current[*joltage] == 0 {
                return None;
            } else {
                current[*joltage] -= 1;
            }
        }
    }
    Some(current)
}

fn all_patterns(machine: &Machine) -> HashMap<Vec<bool>, Vec<Vec<usize>>> {
    let mut possible: HashMap<Vec<bool>, Vec<Vec<usize>>> = HashMap::new();
    let range: Vec<usize> = (0..machine.buttons.len()).collect();
    let combinations: Vec<Vec<usize>> = combinations(&range);

    for bis in combinations {
        let mut pattern = vec![false; machine.lights.len()];
        for bi in &bis {
            let press = &machine.buttons[*bi];
            press_button_mut(&mut pattern, &press);
        }
        if let Some(pos) = possible.get_mut(&pattern) {
            pos.push(bis);
        } else {
            possible.insert(pattern, vec![bis]);
        }
    }
    possible
}

fn combinations(buttons: &[usize]) -> Vec<Vec<usize>> {
    if buttons.len() == 0 {
        return vec![vec![]; 1];
    }

    let mut temp = Vec::new();
    let sub = combinations(&buttons[1..]);
    for c in sub {
        let mut new = c.clone();
        new.push(buttons[0]);
        temp.push(new);
        temp.push(c);
    }
    temp
}
