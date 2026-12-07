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

fn get_unique_characters(barcode: &str) -> Vec<char> {
    let mut char_vec = Vec::new();
    for c in barcode.chars() {
        if c == '?' || c == '\n' {
            continue;
        }
        if !char_vec.contains(&c) {
            char_vec.push(c);
        }
    }
    char_vec
}

fn check_barcode_length(barcode: &str, instruction_size: usize) -> bool {
    let mut window = vec!['?'; instruction_size];
    for (x, c) in barcode.chars().enumerate() {
        let pos = x % instruction_size;
        if c == '?' {
            continue;
        }
        if window[pos] == '?' {
            window[pos] = c;
        } else if window[pos] != c {
            return false;
        }
    }
    true
}

fn calculate_optimal_barcode(barcode: &str, characters: &[char]) -> usize {
    if characters.len() <= 1 {
        return 1;
    }
    for x in characters.len()..barcode.len() {
        if check_barcode_length(barcode, x) {
            return x;
        }
    }
    barcode.len()
}

fn main() {
    println!("Hello, world!");
    let mut sum: usize = 0;
    if let Ok(barcodes) = read_lines("./barcodes") {
        for barcode in barcodes.map_while(Result::ok) {
            let unique = get_unique_characters(&barcode);
            let count = calculate_optimal_barcode(&barcode, &unique);
            sum += count;
        }
    }
    println!("{}", sum);
}
