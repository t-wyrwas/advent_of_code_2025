use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

struct Voltage {
    value: u32,
    index: usize,
}

fn main() {
    let input = File::open("input2");
    let reader = BufReader::new(input.unwrap());

    let mut total_voltage: u64 = 0;
    const BATTERIES_COUNT: usize = 12;

    for l in reader.lines() {
        let line = l.unwrap();

        let indexed_line: Vec<Voltage> = line
            .chars()
            .map(|c| c.to_string().parse().expect("Expected number"))
            .enumerate()
            .map(|x| Voltage {
                index: x.0,
                value: x.1,
            })
            .collect();

        let line_len = indexed_line.len();
        let mut current_total: u64 = 0;
        let mut lower_bound = 0;
        let mut upper_bound = line_len - BATTERIES_COUNT + 1 ;

        for _ in 0..BATTERIES_COUNT {
            let current_max = indexed_line[lower_bound..upper_bound]
                .iter()
                .max_by(|x, y| {
                    if x.value == y.value {
                        if x.index == y.index {
                            return std::cmp::Ordering::Equal
                        } else if x.index < y.index {
                            return std::cmp::Ordering::Greater
                        } else {
                            return std::cmp::Ordering::Less
                        }
                    } else if x.value > y.value {
                        std::cmp::Ordering::Greater
                    } else {
                        std::cmp::Ordering::Less
                    }
                })
                .take()
                .expect("Expects value");
            current_total = current_total * 10 + current_max.value as u64;
            lower_bound = current_max.index + 1;
            upper_bound += 1;
        }
        dbg!(current_total);
        total_voltage += current_total;

    }

    dbg!(total_voltage);
}
