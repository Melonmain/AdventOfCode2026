use std::collections::HashMap;

const fn way(c: char) -> i32 {
    match c {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => panic!("invalid step"),
    }
}

fn run_steps(steps: &str) -> i32 {
    let mut position = 1;
    let mut step_count = 0;
    for c in steps.chars() {
        let new_position = way(c);
        if new_position < position {
            step_count += (new_position + 6) - position;
        } else if new_position == position {
            step_count += 6;
        } else {
            step_count += new_position - position;
        }
        position = new_position;
    }
    step_count
}

fn max_walking(steps: &str) -> String {
    // roygbv -> längste weg: r -> v -> b -> g -> y -> o
    let mut char_count: HashMap<char, usize> = HashMap::from([('r', 0), ('o', 0), ('y', 0), ('g', 0), ('b', 0), ('v', 0)]);
    for c in steps.chars() {
        let count = char_count.entry(c).or_insert(0);
        *count += 1;
    }

    ['r', 'v', 'b', 'g', 'y', 'o']
        .into_iter()
        .flat_map(|c| std::iter::repeat_n(c, char_count[&c]))
        .collect()
}

fn main() {
    let steps = String::from(
        "yrogyrrgyorvgoyoogyygvgoyggggyovogogggryygyggyygvygoorgrovvvrgrgggyoryygovogoogggyygooyyrgoyogroryooogggorgrooygvgooooggvoyogvvrooygyggyygyovoyrryogvrgrrvvggrryyoyoyggoooggogyygvgygyggryggoyoyyrgvoyyyyggyvrvggygggrooogrrryrgoryyrrryyvogggogggvgoogroyyyyrgoryooyyyoogvrgroyryoyyoyrryyogooyvyoogrgygggyogyvyogoyrrgyvogyggorvvvgyorogyvrrgrgogyovryggyvvyvygroryvyrygogvgvvgggrygroogoogrgogyrvyvogrvyogrgyrgggyyroorygoorygyoygoorygrvrogrrggrrvryoggrvyovgrooyoogoryryrroryggogyygoovyyggrrggvyggrrrorgrrvgovrgrrgyryyoyvogyyrggvygoroogvgvyvgvvyogoyrrygyygyrogyogggoyvyooryorovyoggovrooovgyyooyryooyygyygoyvyrrogrggyoroorvgogogyrovvooorgyyrrgvggooryyrrrorogroogvoroyovroggogogygrygooggryogvrgggryyvyooooryrgyyrrorrgrogvrgyrogyoryyvogvovogvoooroorrygrvogyorogyooyroyggrogygvgryrororvgygyygyrgyvryrrgryyyyvgrvoyryvggyooyyvvyroyygvgggoryyrrgoyrvovyryggoroygvyrogoyogvvoygrgvvrggovggrgogggogooorggogygvvyrgvgvyrgrgyoggyvgvyooooggooroyooyyvgrovrgyyoyoovrygvogyorrgoggyyyvgyyyvvoyoyrovyyrvygrogooogyyyrrvygogrvgyoooyygvgoygoyrrggroyvgggggygoggro",
    );

    let solution2 = max_walking(&steps);

    println!("{}", run_steps(&steps));
    println!("{}", run_steps(&solution2));
}
