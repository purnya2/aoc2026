use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let pattern = "roygbv";

    let input: String =
        fs::read_to_string("input.txt").expect("Should have been able to read the file");

    println!("distance \t\t{:?}", distance(&input, pattern));

    let new_input = reorder_input(input, pattern);
    println!("the better distance \t{:?}", distance(&new_input, pattern));
}

fn distance(input: &String, pattern: &str) -> usize {
    let mut dist_acc = 0;
    let mut pos: usize = 0;

    for c in input.chars() {
        let Some(target_index) = target_pos(pattern, c) else {
            continue;
        };

        if pos < target_index {
            dist_acc += target_index - pos;
        } else if pos == target_index {
            dist_acc += pattern.chars().count();
        } else if pos > target_index {
            dist_acc += pattern.chars().count() - pos + target_index;
        }

        pos = target_index;
    }
    return dist_acc;
}

fn reorder_input(input: String, pattern: &str) -> String {
    let mut out_string = "".to_string();

    let mut target_enumerator: HashMap<char, usize> = HashMap::new();

    for c in input.chars() {
        if c == '\n' {
            continue;
        }
        if !target_enumerator.contains_key(&c) {
            (&mut target_enumerator).insert(c, 1);
        } else {
            let value = target_enumerator.get_mut(&c).unwrap();
            *value += 1;
        }
    }

    let mut ordered_list: Vec<_> = target_enumerator.iter().collect();

    ordered_list.sort_by_key(|a| reorder_pattern(target_pos(pattern, *(*a).0).unwrap(), pattern));

    // assemble ts
    for e in ordered_list {
        let append_str = e.0.to_string().repeat(*e.1);
        out_string.push_str(&append_str);
    }

    return out_string;
}

fn reorder_pattern(t_pos: usize, pattern: &str) -> usize {
    if t_pos == 0 {
        return t_pos;
    }

    pattern.chars().count() - t_pos
}

fn target_pos(pattern: &str, c: char) -> Option<usize> {
    pattern.chars().position(|fc| fc == c)
}
