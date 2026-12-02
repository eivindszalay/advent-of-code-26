use core::panic;
use std::fs::read_to_string;

/// correct answer is 3625
pub fn part1() -> usize {
    let ints: Vec<u32> = read_to_string("src/in/dec02.in")
        .unwrap()
        .chars()
        .map(|c| {
            let int = match c {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => panic!("invalid")
            };
            int
        })
        .collect();
    let mut sum = 0;
    let mut s = 0;
    for i in ints {
        if s<i {
            sum += i-s;
        } else if s>i {
            sum += 6+i-s;
        } else if i==s {
            sum += 6;
        }
        s = i;
    }
    sum.try_into().unwrap()
}

/// correct answer is 6007
pub fn part2() -> usize {
    let ints = read_to_string("src/in/dec02.in").unwrap();
    let colors = ints.chars();
    let rs = colors.clone().filter(|c| *c=='r').count();
    let os = colors.clone().filter(|c| *c=='o').count();
    let ys = colors.clone().filter(|c| *c=='y').count();
    let gs = colors.clone().filter(|c| *c=='g').count();
    let bs = colors.clone().filter(|c| *c=='b').count();
    let vs = colors.clone().filter(|c| *c=='v').count();
    (rs+bs+os+ys+gs+vs)*6-5
}

