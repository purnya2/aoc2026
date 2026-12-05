use std::collections::HashSet;
use std::fmt::Debug;
use std::fs;
use std::time::Instant;

use regex::Regex;

#[derive(Debug, Clone, Copy)]
enum Command {
    Append(i32),
    Mul(i32),
    Div(i32),
    Transform(i32, i32),
    Oct,
    Bksp,
}

fn parse_commands(input: &str) -> Vec<Command> {
    let mut commands: Vec<Command> = Vec::new();

    // Disclaimer : AI was used here to make the regex
    let re = Regex::new(
        r"\[(?:(?P<range>\d+->\d+)|(?P<star>\*\d+)|(?P<slash>/\d+)|(?P<num>\d+)|(?P<key>[A-Za-z]+))\]",
    ).unwrap();

    // not for these tho... im learning...
    let re_arrow = Regex::new(r"(?P<lhs>\d)->(?P<rhs>\d)").unwrap();
    let re_op = Regex::new(r"[\*|\/](?P<val>\d)").unwrap();

    for cap in re.captures_iter(input) {
        if let Some(m) = cap.name("range") {
            let inner_cap = re_arrow.captures(m.as_str()).unwrap();

            let lhs: i32 = inner_cap[1].parse().unwrap();
            let rhs: i32 = inner_cap[2].parse().unwrap();

            commands.push(Command::Transform(lhs, rhs));
        }
        if let Some(m) = cap.name("star") {
            let inner_cap = re_op.captures(m.as_str()).unwrap();
            let val: i32 = inner_cap[1].parse().unwrap();

            commands.push(Command::Mul(val));
        }
        if let Some(m) = cap.name("slash") {
            let inner_cap = re_op.captures(m.as_str()).unwrap();
            let val: i32 = inner_cap[1].parse().unwrap();
            commands.push(Command::Div(val));
        }
        if let Some(m) = cap.name("num") {
            let val: i32 = m.as_str().parse().unwrap();
            commands.push(Command::Append(val));
        }
        if let Some(m) = cap.name("key") {
            let key = m.as_str();
            match key {
                "oct" => commands.push(Command::Oct),
                "bksp" => commands.push(Command::Bksp),
                _ => panic!("what?"),
            }
        }
    }
    commands
}

fn traverse(combinations: &mut HashSet<i32>, commands: &Vec<Command>, level: usize, n: i32) {
    combinations.insert(n);
    if level == 0 {
        return;
    }
    if n == 0 {
        for cmd in commands {
            match cmd {
                Command::Append(val) => {
                    traverse(combinations, commands, level - 1, *val);
                }
                Command::Transform(lhs, rhs) => {
                    if *lhs != 0 {
                        continue;
                    } else {
                        traverse(combinations, commands, level - 1, *rhs);
                    }
                }
                _ => continue,
            }
        }
    } else {
        for cmd in commands {
            match cmd {
                Command::Append(val) => {
                    traverse(combinations, commands, level - 1, n * 10 + val);
                }
                Command::Mul(val) => {
                    traverse(combinations, commands, level - 1, n * val);
                }
                Command::Div(val) => {
                    traverse(combinations, commands, level - 1, n / val);
                }
                Command::Transform(lhs, rhs) => {
                    traverse(
                        combinations,
                        commands,
                        level - 1,
                        transform_num(n, *lhs, *rhs),
                    );
                }
                Command::Oct => {
                    traverse(combinations, commands, level - 1, oct(n));
                }
                Command::Bksp => {
                    if n / 10 == 0 {
                        continue;
                    } else {
                        traverse(combinations, commands, level - 1, n / 10);
                    }
                }
            }
        }
    }
}

fn traversep2(combinations: &mut HashSet<i32>, commands: &Vec<Command>, n: i32) {
    if n / 10000 > 0 {
        return;
    }

    match combinations.contains(&n) {
        false => (),
        true => return,
    }

    combinations.insert(n);

    if n == 0 {
        for cmd in commands {
            match cmd {
                Command::Append(val) => {
                    traversep2(combinations, commands, *val);
                }
                Command::Transform(lhs, rhs) => {
                    if *lhs != 0 {
                        continue;
                    } else {
                        traversep2(combinations, commands, *rhs);
                    }
                }
                _ => continue,
            }
        }
    } else {
        for cmd in commands {
            match cmd {
                Command::Append(val) => {
                    traversep2(combinations, commands, n * 10 + val);
                }
                Command::Mul(val) => {
                    traversep2(combinations, commands, n * val);
                }
                Command::Div(val) => {
                    traversep2(combinations, commands, n / val);
                }
                Command::Transform(lhs, rhs) => {
                    traversep2(combinations, commands, transform_num(n, *lhs, *rhs));
                }
                Command::Oct => {
                    traversep2(combinations, commands, oct(n));
                }
                Command::Bksp => {
                    traversep2(combinations, commands, n / 10);
                }
            }
        }
    }
}

fn transform_num(input: i32, from: i32, to: i32) -> i32 {
    input
        .to_string()
        .chars()
        .map(|c| {
            if c == char::from_digit(from as u32, 10).unwrap() {
                char::from_digit(to as u32, 10).unwrap()
            } else {
                c
            }
        })
        .collect::<String>()
        .parse()
        .unwrap()
}

fn oct(val: i32) -> i32 {
    let mut input = val;
    let mut oct_num = 0;
    let mut count = 1;

    while (input != 0) {
        let rest = input % 8;
        oct_num += rest * count;

        count = count * 10;

        input /= 8;
    }

    oct_num
}

fn main() {
    let input: String =
        fs::read_to_string("input.txt").expect("Should have been able to read the file");

    let commands = parse_commands(&input);

    let mut combinations: HashSet<i32> = HashSet::new();
    traverse(&mut combinations, &commands, 3, 0);
    let start: Instant = Instant::now();
    println!("p1: {:?}", combinations.iter().sum::<i32>());
    let p1_elapsed = start.elapsed();

    let mut combinations2: HashSet<i32> = HashSet::new();
    traversep2(&mut combinations2, &commands, 0);
    let start: Instant = Instant::now();
    println!("p2: {:?}", combinations2.iter().sum::<i32>());
    let p2_elapsed = start.elapsed();

    println!("p1 took: {:?}", p1_elapsed);
    println!("p2 took: {:?}", p2_elapsed);

    println!("total:  {:?}", p1_elapsed + p2_elapsed);
}
