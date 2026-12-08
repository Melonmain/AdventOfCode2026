fn build_password(seed: &str, length: usize, start: usize) -> String {
    let mut res = String::with_capacity(length + start + 1000);
    res.push_str(seed);
    let mut x = 0;
    while res.len() < length + start {
        let rev: String = res[x..2 * x + 1].chars().rev().collect();
        res.push_str(&rev);
        x += 1;
    }
    res
}

fn main() {
    println!("Hello, world!");
    let seed = "cwnfmhvt".to_string();
    let start = 1347 - 1;
    let length = 16;
    let steps = build_password(&seed, length, start);
    println!("{}", &steps[start..start + length]);
}
