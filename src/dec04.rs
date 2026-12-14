

use std::fs::read_to_string;




/// correct answer is 7934
pub fn part1() -> usize {
    let mut sum = 0;
    for line in read_to_string("src/in/dec04.in").unwrap().lines() {
        sum += get_minimum_repating_substring(&line.to_string()).len();
    }
    sum
}

/// correct answer is 1684
pub fn part2() -> usize {
    let mut input = read_to_string("src/in/dec04.in").unwrap();
    input.retain(|c| !c.is_whitespace());
    get_minimum_repating_substring(&input).len()
}


fn get_minimum_repating_substring(_string: &String) -> String {
    let string: Vec<char> = _string.chars().collect();
    let n = string.len();
    for k in 1..n {
        let mut mrs: Vec<char> = "_".repeat(k).chars().collect();
        for i in 0..n {
            let c = string.get(i).unwrap();
            let l = mrs.get(i%k).unwrap();
            if *c == '?' {
                if i==n-1 {return mrs.iter().collect();}
                continue;
            } else if l == c {
                if i==n-1 {return mrs.iter().collect();}
                continue;
            } else if *l == '_' {
                mrs[i%k] = *c;
                if i==n-1 {return mrs.iter().collect();}
            } else {
                break;
            }

        }
    }
    return _string.clone();
}