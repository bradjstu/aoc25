use std::{
    fs::File,
    io::{BufRead, BufReader},
};

pub fn get_first_line(path: &str) -> String {
    let f = File::open(path);
    match f {
        Ok(file) => {
            let mut reader = BufReader::new(file);
            let mut s = String::new();
            let _ = reader.read_line(&mut s);
            s
        }
        Err(e) => panic!("{}", e),
    }
}

pub fn get_lines(path: &str) -> Vec<String> {
    let f = File::open(path);
    match f {
        Ok(file) => {
            let reader = BufReader::new(file);
            reader.lines().collect::<Result<_, _>>().unwrap()
        }
        Err(e) => panic!("{}", e),
    }
}

pub fn line_by_line(path: &str, fnc: fn(String)) {
    let f = File::open(path);
    match f {
        Ok(file) => {
            let reader = BufReader::new(file);
            for line in reader.lines() {
                fnc(line.unwrap());
            }
        }
        Err(e) => panic!("{}", e),
    }
}
