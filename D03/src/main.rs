use std::{cmp::max, fs};

const HEIGTH: usize = 141;
const WIDTH: usize = HEIGTH;

fn find_all_offsets(
    arr: &[[bool; WIDTH]; HEIGTH],
    x_arg: usize,
    y_arg: usize,
) -> Vec<(usize, usize)> {
    let mut res = Vec::new();
    for x in 1..WIDTH - x_arg {
        for y in 0..HEIGTH - y_arg {
            if arr[y_arg + y][x_arg + x] {
                res.push((x, y));
            }
        }
    }
    res
}

fn compute_rotated_squares(arr: [[bool; WIDTH]; HEIGTH]) -> i32 {
    let mut count: i32 = 0;
    for x in 0..WIDTH - 1 {
        for y in 0..HEIGTH - 1 {
            if arr[y][x] {
                for (x_offset, y_offset) in find_all_offsets(&arr, x, y) {
                    let found_x = x + x_offset;
                    let found_y = y + y_offset;
                    if !(x >= y_offset && found_x >= y_offset && found_y + x_offset < HEIGTH) {
                        continue;
                    }
                    if arr[y + x_offset][x - y_offset]
                        && arr[found_y + x_offset][found_x - y_offset]
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn compute_squares(arr: [[bool; WIDTH]; HEIGTH]) -> i32 {
    let mut count: i32 = 0;
    for x in 0..WIDTH - 1 {
        for y in 0..HEIGTH - 1 {
            if arr[y][x] {
                let pos = max(x, y);
                for offset in (pos + 1)..WIDTH {
                    let act_offset = offset - pos;
                    if arr[y + act_offset][x + act_offset]
                        && arr[y][x + act_offset]
                        && arr[y + act_offset][x]
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn create_array(data: &str) -> [[bool; WIDTH]; HEIGTH] {
    let mut array: [[bool; WIDTH]; HEIGTH] = [[false; WIDTH]; HEIGTH];
    let mut x = 0;
    let mut y = 0;
    for c in data.chars() {
        match c {
            '\n' => {
                y += 1;
                x = 0;
                continue;
            }
            '.' => {}
            '#' => {
                array[y][x] = true;
            }
            _ => panic!("wrong char found"),
        }
        x += 1;
    }
    //println!("{:?}", array);
    array
}

fn main() {
    let data_str = fs::read_to_string("map.txt").expect("Should be able to read hosts file");
    let data = create_array(&data_str);
    println!("{}", compute_squares(data));
    println!("{}", compute_rotated_squares(data));
}
