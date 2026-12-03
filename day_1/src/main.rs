use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let contents = fs::read_to_string("text.txt").expect("Should have been able to read the file");

    let mut id_enumerator: HashMap<i32, i32> = HashMap::new();

    for str in contents.lines() {
        let num = str.parse::<i32>().unwrap();

        if !id_enumerator.contains_key(&num) {
            (&mut id_enumerator).insert(num, 1);
        } else {
            let value = id_enumerator.get_mut(&num).unwrap();
            *value += 1;
        }
    }

    let mut ordered_list: Vec<(&i32, &i32)> = id_enumerator.iter().collect();

    ordered_list.sort_by_key(|a| a.1);

    //let thing: i32 = ordered_list.iter().rev().map(|e| e.0).take(3).product(); // vabb ts e' per quiz 1
    let solution: i32 = ordered_list.iter().map(|e| e.0).take(3).product();

    println!("{:?}", ordered_list);
    println!("{:?}", solution);
}
