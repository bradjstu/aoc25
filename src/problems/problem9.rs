use std::{
    cmp::{max, min},
    ops::{Div, Rem},
};

use crate::utils::files::get_lines;

pub fn part1() {
    let lines = get_lines("problems/9/input1");
    let mut points: Vec<(usize, usize)> = Vec::new();
    for line in lines {
        let coords: Vec<usize> = line
            .split(',')
            .map(|a| a.parse::<usize>().unwrap())
            .collect();
        points.push((coords[0], coords[1]));
    }
    let mut max_area = 0;
    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            let point1 = points[i];
            let point2 = points[j];
            let area = calculate_area(point1, point2);
            if max_area < area {
                max_area = area;
            }
        }
    }
    println!("{}", max_area);
}

fn calculate_area((ax, ay): (usize, usize), (bx, by): (usize, usize)) -> usize {
    let diffx = ax.abs_diff(bx);
    let diffy = ay.abs_diff(by);
    (diffx + 1) * (diffy + 1)
}

pub fn part2() {
    let lines = get_lines("problems/9/input1");
    let mut points: Vec<(usize, usize)> = Vec::new();
    for line in lines {
        let coords: Vec<usize> = line
            .split(',')
            .map(|a| a.parse::<usize>().unwrap())
            .collect();
        points.push((coords[0], coords[1]));
    }

    let mut areas: Vec<(usize, usize, usize, usize, usize)> = Vec::new();
    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            let point1 = points[i];
            let point2 = points[j];
            let area = calculate_area(point1, point2);
            areas.push((area, point1.0, point1.1, point2.0, point2.1));
        }
    }
    areas.sort_by(|a, b| a.0.cmp(&b.0).reverse());
    // println!("{:?}", areas);

    let mut h_lines: Vec<(usize, usize, usize)> = Vec::new();
    let mut v_lines: Vec<(usize, usize, usize)> = Vec::new();
    for i in 0..points.len() {
        let p0: (usize, usize);
        let p1: (usize, usize);
        if i == points.len() - 1 {
            p0 = points[i];
            p1 = points[0];
        } else {
            p0 = points[i];
            p1 = points[i + 1];
        }
        if p0.1 == p1.1 {
            let low_x = min(p0.0, p1.0);
            let high_x = max(p0.0, p1.0);
            h_lines.push((p0.1, low_x, high_x));
            if p0.0 == p1.0 {
                panic!()
            }
        }
        if p0.0 == p1.0 {
            let low_y = min(p0.1, p1.1);
            let high_y = max(p0.1, p1.1);
            v_lines.push((p0.0, low_y, high_y));
            if p0.1 == p1.1 {
                panic!()
            }
        }
    }

    let max_area = max_area(&areas, &h_lines, &v_lines);
    println!("{}", max_area);
}

fn max_area(
    areas: &Vec<(usize, usize, usize, usize, usize)>,
    h_lines: &Vec<(usize, usize, usize)>,
    v_lines: &Vec<(usize, usize, usize)>,
) -> usize {
    for area in areas {
        if is_area_allowed_and_inside(area, h_lines, v_lines) {
            return area.0;
        }
    }
    panic!()
}

fn is_area_allowed_and_inside(
    area: &(usize, usize, usize, usize, usize),
    h_lines: &Vec<(usize, usize, usize)>,
    v_lines: &Vec<(usize, usize, usize)>,
) -> bool {
    let low_x = min(area.1, area.3);
    let high_x = max(area.1, area.3);
    let low_y = min(area.2, area.4);
    let high_y = max(area.2, area.4);
    for h in h_lines {
        if intersects(low_y, high_y, low_x, high_x, *h) {
            return false;
        }
    }
    for v in v_lines {
        if intersects(low_x, high_x, low_y, high_y, *v) {
            return false;
        }
    }
    let mid_x = (area.1 + area.3).div(2);
    let mid_y = (area.2 + area.4).div(2);
    inside(h_lines, v_lines, mid_x, mid_y)
}

fn intersects(
    low_para: usize,
    high_para: usize,
    low_perp: usize,
    high_perp: usize,
    (para, perp1, perp2): (usize, usize, usize),
) -> bool {
    if para >= high_para || para <= low_para {
        return false;
    }
    if perp1 > high_perp || perp2 < low_perp {
        return false;
    }
    if perp1 <= low_perp && perp2 > low_perp || perp2 >= high_perp && perp1 < high_perp {
        return true;
    }

    false
}

fn inside(
    h_lines: &Vec<(usize, usize, usize)>,
    v_lines: &Vec<(usize, usize, usize)>,
    i: usize,
    j: usize,
) -> bool {
    let mut crossed_h = 0;
    for h in h_lines {
        if j > h.0 && i > h.1 && i <= h.2 {
            crossed_h += 1;
        }
    }
    crossed_h.rem(2) == 1
}
