// [/3] [*9] [9] [*7] [bksp] [oct] [0->3] [1->9] [7]

use std::collections::HashSet;

fn void(num: u32) -> u32 {
    num
}

fn div(zaehler: u32, nenner: u32) -> u32 {
    zaehler / nenner
}

fn make_div(nenner: u32) -> impl Fn(u32) -> u32 {
    move |zaehler| div(zaehler, nenner)
}

fn mul(a: u32, b: u32) -> u32 {
    if a * b > 9999 { b } else { a * b }
}

fn make_mul(a: u32) -> impl Fn(u32) -> u32 {
    move |b| mul(a, b)
}

fn number(cur: u32, num: u32) -> u32 {
    if cur <= 999 { cur * 10 + num } else { cur }
}

fn make_number(num: u32) -> impl Fn(u32) -> u32 {
    move |cur| number(cur, num)
}

fn backspace(num: u32) -> u32 {
    num / 10
}

fn octetify(num_: u32) -> u32 {
    if num_ == 1 {
        return 1;
    }
    let mut num = num_;
    let mut e = 0;
    for x in 1..num {
        if 8_u32.pow(x) > num {
            e = x;
            break;
        }
    }
    let mut result = 0;
    for x in (0..e).rev() {
        let octet = num / (8_u32.pow(x));
        result = result * 10 + octet;
        num -= octet * (8_u32.pow(x));
    }
    if result > 9999 { num_ } else { result }
}

fn map_number(num: u32, old: u32, new: u32) -> u32 {
    let num_text = num.to_string();
    let old_text = old.to_string();
    let new_text = new.to_string();
    let new_text = num_text.replace(&old_text, &new_text);
    new_text.parse::<u32>().unwrap()
}

fn map_map_number(old: u32, new: u32) -> impl Fn(u32) -> u32 {
    move |num| map_number(num, old, new)
}

// [/3] [*9] [9] [*7] [bksp] [oct] [0->3] [1->9] [7]
fn compute_all() -> HashSet<u32> {
    let mut numbers: HashSet<u32> = HashSet::new();
    let functions: [Box<dyn Fn(u32) -> u32>; 10] = [
        Box::new(void),
        Box::new(make_number(9)),
        Box::new(make_number(7)),
        Box::new(make_div(3)),
        Box::new(make_mul(9)),
        Box::new(make_mul(7)),
        Box::new(backspace),
        Box::new(octetify),
        Box::new(map_map_number(0, 3)),
        Box::new(map_map_number(1, 9)),
    ];

    for x in &functions {
        for y in &functions {
            for z in &functions {
                let val = x(y(z(0)));
                numbers.insert(val);
            }
        }
    }
    numbers
}

fn compute_all_numbers() -> HashSet<u32> {
    let mut numbers: HashSet<u32> = HashSet::new();
    let functions: [Box<dyn Fn(u32) -> u32>; 9] = [
        Box::new(make_number(9)),
        Box::new(make_number(7)),
        Box::new(make_div(3)),
        Box::new(make_mul(9)),
        Box::new(make_mul(7)),
        Box::new(backspace),
        Box::new(octetify),
        Box::new(map_map_number(0, 3)),
        Box::new(map_map_number(1, 9)),
    ];
    let mut to_do_numbers: Vec<u32> = Vec::new();
    to_do_numbers.push(0);
    while let Some(x) = to_do_numbers.pop() {
        for func in &functions {
            let n = func(x);
            if numbers.insert(n) {
                to_do_numbers.push(n);
            }
        }
    }

    numbers
}

fn main() {
    println!("Hello, world!");
    let numbers = compute_all_numbers();
    println!("{:?}", numbers);
    let erg: u32 = numbers.iter().sum();
    println!("{}", erg);
}
