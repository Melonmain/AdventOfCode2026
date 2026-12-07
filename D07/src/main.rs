use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

#[derive(Clone)]
enum Method {
    Position(i32, i32),
    Between(String, String),
    Distance(String, i32, i32),
}

fn find_position(var: &Method, map: &HashMap<String, Method>) -> (i32, i32) {
    match var {
        Method::Position(x, y) => (*x, *y),
        Method::Between(a, b) => {
            let (a1, a2) = find_position(&map[a], map);
            let (b1, b2) = find_position(&map[b], map);
            ((a1 + b1) / 2, (a2 + b2) / 2)
        }
        Method::Distance(center, x, y) => {
            let (a1, a2) = find_position(&map[center], map);
            (a1 + x, a2 + y)
        }
    }
}

fn convert_string(text: String) -> (String, Method) {
    let words: Vec<&str> = text.split(" ").collect();
    match words[2] {
        "at" => {
            if let Some((a, b)) = words[3].split_once(",") {
                return (
                    words[0].to_string(),
                    Method::Position(a.parse().unwrap(), b.parse().unwrap()),
                );
            } else {
                panic!("couldnt split string")
            }
        }
        "between" => {
            return (
                words[0].to_string(),
                Method::Between(words[3].to_string(), words[5].to_string()),
            );
        }
        _ => {
            let x: Vec<i32> = words[2]
                .split(",")
                .map(|x| x.parse::<i32>().unwrap())
                .collect();
            return (
                words[0].to_string(),
                Method::Distance(words[4].to_string(), x[0], x[1]),
            );
        }
    }
}

fn insert_string(map: &mut HashMap<String, Method>, text: String) -> () {
    let (name, meth) = convert_string(text);
    map.insert(name, meth);
}

fn main() {
    println!("Hello, world!");
    let mut map = HashMap::new();
    if let Ok(positions) = read_lines("./positions") {
        for position in positions.map_while(Result::ok) {
            insert_string(&mut map, position);
        }
    }
    let (x, y) = find_position(&map["SHOVEL"], &map);
    println!("{},{}", x, y);
}
