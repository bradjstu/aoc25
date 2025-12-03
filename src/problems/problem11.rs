use std::collections::HashMap;

use crate::utils::files::get_lines;

pub fn part1() {
    let lines = get_lines("problems/11/input1");
    let mut connections: HashMap<String, Vec<String>> = HashMap::with_capacity(lines.len());
    for line in lines {
        if let Some((device, rest)) = line.split_once(':') {
            let outputs: Vec<String> = rest.split_whitespace().map(|a| a.to_string()).collect();
            connections.insert(device.to_string(), outputs);
        }
    }
    let you = connections.get("you").expect("no you");
    let total = dfs(&connections, ("you", you));
    println!("{}", total);
}

fn dfs(
    connections: &HashMap<String, Vec<String>>,
    (device, outputs): (&str, &Vec<String>),
) -> usize {
    let mut total = 0;
    for output in outputs {
        if output == "out" {
            total += 1;
            continue;
        }
        let next = connections
            .get(output)
            .expect(&format!("id not found {}", output));
        total += dfs(connections, (output, next));
    }
    total
}

pub fn part2() {
    let lines = get_lines("problems/11/input1");
    let mut connections: HashMap<String, Vec<String>> = HashMap::with_capacity(lines.len());
    for line in lines {
        if let Some((device, rest)) = line.split_once(':') {
            let outputs: Vec<String> = rest.split_whitespace().map(|a| a.to_string()).collect();
            connections.insert(device.to_string(), outputs);
        }
    }
    let svr = connections.get("svr").expect("no svr");
    let mut memo: HashMap<String, (usize, usize, usize, usize)> = HashMap::new();
    let total = dfs2(&connections, &mut memo, ("svr", svr));
    println!("{:?}", total);
}

fn dfs2(
    connections: &HashMap<String, Vec<String>>,
    memo: &mut HashMap<String, (usize, usize, usize, usize)>,
    (device, outputs): (&str, &Vec<String>),
) -> (usize, usize, usize, usize) {
    if let Some(count) = memo.get(device) {
        return *count;
    }
    let mut nonec = 0;
    let mut bothc = 0;
    let mut dacc = 0;
    let mut fftc = 0;

    for output in outputs {
        if output == "out" {
            nonec += 1;
            continue;
        }
        let next = connections
            .get(output)
            .expect(&format!("id not found {}", output));
        let (nnc, nbc, ndc, nfc) = dfs2(connections, memo, (output, next));
        nonec += nnc;
        bothc += nbc;
        dacc += ndc;
        fftc += nfc;
    }
    if device == "dac" {
        dacc += nonec;
        nonec = 0;
        bothc += fftc;
        fftc = 0;
    } else if device == "fft" {
        fftc += nonec;
        nonec = 0;
        bothc += dacc;
        dacc = 0;
    }

    memo.insert(device.to_string(), (nonec, bothc, dacc, fftc));
    (nonec, bothc, dacc, fftc)
}
