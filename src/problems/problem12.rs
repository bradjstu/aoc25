use crate::utils::files::get_lines;

#[derive(Debug, Clone)]
struct Shape {
    shape: Vec<Vec<bool>>,
}

#[derive(Debug, Clone)]
struct Problem {
    x_size: usize,
    y_size: usize,
    shapes_required: Vec<usize>,
}

fn unpack(lines: Vec<String>) -> (Vec<Shape>, Vec<Problem>) {
    let mut shapes = Vec::new();
    let mut problems = Vec::new();
    let mut s = Vec::new();
    for line in lines {
        if line.contains('x') {
            let (x, rest) = line.split_once('x').unwrap();
            let (y, rest) = rest.split_once(':').unwrap();
            let req = rest
                .split_whitespace()
                .map(|a| a.parse::<usize>().unwrap())
                .collect();
            let problem = Problem {
                x_size: x.parse::<usize>().unwrap(),
                y_size: y.parse::<usize>().unwrap(),
                shapes_required: req,
            };
            problems.push(problem);
        } else if line.is_empty() || line.contains(':') {
            if s.len() == 3 {
                let shape = Shape { shape: s };
                shapes.push(shape);
                s = Vec::new();
            }
            continue;
        } else {
            let mut shape_line = Vec::new();
            for char in line.chars() {
                match char {
                    '#' => shape_line.push(true),
                    '.' => shape_line.push(false),
                    _ => panic!(),
                }
            }
            s.push(shape_line);
        }
    }
    (shapes, problems)
}

pub fn part1() {
    let (shapes, problems) = unpack(get_lines("problems/12/input1"));
    // println!("{:?} - {:?}", shapes, problems);

    let mut total = 0;
    for problem in problems {
        let count: usize = problem.shapes_required.iter().sum();
        let size = problem.y_size * problem.x_size;
        if count * 9 <= size {
            total += 1;
        }
    }
    println!("{}", total);
}

pub fn part2() {}
