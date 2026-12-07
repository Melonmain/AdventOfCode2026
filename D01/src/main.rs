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

fn main() {
    println!("Hello, world!");
    let mut ids = HashMap::new();
    if let Ok(lines) = read_lines("./ids") {
        for line in lines.map_while(Result::ok) {
            ids.entry(line).and_modify(|count| *count += 1).or_insert(1);
        }
    }

    let mut id_vec = ids.iter().collect::<Vec<_>>();
    id_vec.sort_by_key(|entry| *entry.1);

    id_vec.reverse();
    let solution1 = &id_vec[..3];
    println!(
        "{}",
        solution1
            .iter()
            .fold(1, |x, (id, _)| x * id.parse::<i32>().unwrap())
    );

    id_vec.reverse();
    let solution2 = &id_vec[..3];
    println!(
        "{}",
        solution2
            .iter()
            .fold(1, |x, (id, _)| x * id.parse::<i32>().unwrap())
    );
}
