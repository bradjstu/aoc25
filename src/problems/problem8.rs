use std::collections::HashSet;

use crate::utils::files::get_lines;

pub fn part1() {
    let lines = get_lines("problems/8/input1");
    let mut points: Vec<Vec<usize>> = Vec::new();
    for line in lines {
        let coords: Vec<usize> = line
            .split(',')
            .map(|a| a.parse::<usize>().unwrap())
            .collect();
        points.push(coords);
    }
    let mut distances: Vec<(usize, usize, f64)> = Vec::new();
    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            let point1 = &points[i];
            let point2 = &points[j];
            let dis = calculate_distance(point1, point2);
            distances.push((i, j, dis));
        }
    }
    distances.sort_by(|a, b| a.2.total_cmp(&b.2));
    let mut circuits: Vec<HashSet<usize>> = Vec::new();
    for i in 0..1000 {
        let point = distances[i];
        let mut new_circuit = HashSet::new();
        for circuit in &circuits {
            if circuit.contains(&point.0) || circuit.contains(&point.1) {
                new_circuit.extend(circuit);
            }
        }
        circuits.retain(|circuit| !circuit.contains(&point.0) && !circuit.contains(&point.1));
        new_circuit.insert(point.0);
        new_circuit.insert(point.1);
        circuits.push(new_circuit);
    }
    let mut x: Vec<usize> = circuits.iter().map(|a| a.len()).collect();
    x.sort();
    x.reverse();
    let total = x[0] * x[1] * x[2];

    println!("{}", total);
}

fn calculate_distance(a: &Vec<usize>, b: &Vec<usize>) -> f64 {
    let x = a[0].abs_diff(b[0]);
    let y = a[1].abs_diff(b[1]);
    let z = a[2].abs_diff(b[2]);
    ((x.pow(2) + y.pow(2) + z.pow(2)) as f64).sqrt()
}

pub fn part2() {
    let lines = get_lines("problems/8/input1");
    let mut points: Vec<Vec<usize>> = Vec::new();
    for line in lines {
        let coords: Vec<usize> = line
            .split(',')
            .map(|a| a.parse::<usize>().unwrap())
            .collect();
        points.push(coords);
    }
    let mut distances: Vec<(usize, usize, f64)> = Vec::new();
    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            let point1 = &points[i];
            let point2 = &points[j];
            let dis = calculate_distance(point1, point2);
            distances.push((i, j, dis));
        }
    }
    distances.sort_by(|a, b| a.2.total_cmp(&b.2));
    let mut circuits: Vec<HashSet<usize>> = Vec::new();
    let mut last = distances[0];
    for i in 0..distances.len() {
        let point = distances[i];
        last = point;
        let mut new_circuit = HashSet::new();
        for circuit in &circuits {
            if circuit.contains(&point.0) || circuit.contains(&point.1) {
                new_circuit.extend(circuit);
            }
        }
        circuits.retain(|circuit| !circuit.contains(&point.0) && !circuit.contains(&point.1));
        new_circuit.insert(point.0);
        new_circuit.insert(point.1);
        if new_circuit.len() == points.len() {
            break;
        }
        circuits.push(new_circuit);
    }
    let p1 = &points[last.0.clone()];
    let p2 = &points[last.1.clone()];
    let prod = p1[0] * p2[0];
    println!("{}", prod);
}
