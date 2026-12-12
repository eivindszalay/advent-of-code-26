use std::fs::read_to_string;
use std::collections::HashSet;

/// correct answer is 281965740
pub fn part1() -> usize {
    let input = read_to_string("src/in/dec03.in").unwrap();
    let forrest: Vec<&str> = input.lines().collect();
    let n: i32 = forrest.len().try_into().unwrap();
    let mut trees: HashSet<(i32, i32)> = HashSet::new();
    for y in 0..forrest.len() {
        let row = forrest.get(y).unwrap();
        for x in 0..row.len() {
            if row.chars().nth(x).unwrap() == '#' {
                trees.insert((x.try_into().unwrap(), y.try_into().unwrap()));
            }
        }
    }
    let mut squares_count: usize = 0;
    for y1 in 0..n {
        for x1 in 0..n {
            if trees.get(&(x1, y1)) != None  {
                let y2 = y1;
                let mut x2 = x1+1;
                while x2 < n {
                    if trees.get(&(x2, y2)) != None  {
                        let dx = x2-x1;
                        //let dy = y2-y1;
                        if trees.get(&(x2, y2+dx)) != None && trees.get(&(x1, y1+dx)) != None {
                            squares_count += 1;
                        }
                    }
                    x2 += 1;
                }
            }

        }
    }
    squares_count



   
}

/// correct answer is 143638748
pub fn part2() -> usize {
    let input = read_to_string("src/in/dec03.in").unwrap();
    let forrest: Vec<&str> = input.lines().collect();
    let n: i32 = forrest.len().try_into().unwrap();
    let mut trees: HashSet<(i32, i32)> = HashSet::new();
    for y in 0..forrest.len() {
        let row = forrest.get(y).unwrap();
        for x in 0..row.len() {
            if row.chars().nth(x).unwrap() == '#' {
                trees.insert((x.try_into().unwrap(), y.try_into().unwrap()));
            }
        }
    }
    let mut squares_count: usize = 0;
    for y1 in 0..n {
        for x1 in 0..n {
            if trees.get(&(x1, y1)) != None  {
                let mut y2 = y1;
                let mut x2 = x1+1;
                while y2 < n {
                    while x2 < n {
                        if trees.get(&(x2, y2)) != None  {
                            let dx = x2-x1;
                            let dy = y2-y1;
                            if dx>0 {
                                if trees.get(&(x2-dy, y2+dx)) != None && trees.get(&(x1-dy, y1+dx)) != None {
                                    squares_count += 1;
                                }
                            } else if dx<0 && dy<dx {
                                if dy!=dx && trees.get(&(x1+dy, y1+dx)) != None && trees.get(&(x2+dy, y2+dx)) != None {
                                    squares_count += 1;
                                }
                            }
                        }
                        x2 += 1;
                    }
                    // new row
                    y2 += 1;
                    x2 = 0;
                }
            }

        }
    }
    squares_count
}
