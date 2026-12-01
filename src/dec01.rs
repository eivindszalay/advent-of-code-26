use std::fs::read_to_string;
use std::collections::HashMap;

/// correct answer is 281965740
pub fn part1() -> usize {
    let sorted_ids = get_ids_by_occurence();
    let len = sorted_ids.len();
    sorted_ids.get(len.wrapping_sub(1)).unwrap()
    *sorted_ids.get(len.wrapping_sub(2)).unwrap()
    *sorted_ids.get(len.wrapping_sub(3)).unwrap()
}

/// correct answer is 143638748
pub fn part2() -> usize {
    let sorted_ids = get_ids_by_occurence();
    sorted_ids.get(0).unwrap()
    *sorted_ids.get(1).unwrap()
    *sorted_ids.get(2).unwrap()
}

fn get_ids_by_occurence() -> Vec<usize> {
    let mut ids: HashMap<usize, usize> = HashMap::new();
    
    for line in read_to_string("src/in/dec01.in").unwrap().lines() {
        let id = line.parse::<usize>().unwrap();
        let kv = ids.get(&id);

        let mut occs: usize = 1;

        if let Some(_occs) = kv {
            occs = *_occs + 1;
        }
        ids.insert(id, occs);

    }

    let mut id_vec:Vec<usize> = ids
        .into_iter()
        .map(|id| id.0)
        .collect();

    id_vec.sort();
    id_vec
}