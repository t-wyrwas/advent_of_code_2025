use std::fs::File;
use std::io::{self, BufRead};

const MAX_POSITION: i64 = 99;
const MIN_POSITION: i64 = 0;
const FULL_ROUND: i64 = 100;

enum Direction {
    Left(i64),
    Right(i64),
}

impl Direction {
    fn parse_move(move_string: &str) -> Direction {
        let steps = move_string[1..]
            .parse()
            .expect("Expected integer in move. Invalid input?");
        if &move_string[0..1] == "L" {
            Direction::Left(steps)
        } else {
            Direction::Right(steps)
        }
    }

    fn adjust_position(self, position: i64) -> (i64, i64) {
        let mut new_position: i64;
        let mut cross_zero_count = 0;
        match self {
            Direction::Left(value) => {
                new_position = position - value;
                if new_position == 0 {
                    cross_zero_count = 1;
                }
                if new_position < MIN_POSITION {
                    if position == 0 {
                        cross_zero_count = (new_position / FULL_ROUND).abs() as i64
                    } else {
                        cross_zero_count = ((new_position / FULL_ROUND).abs() + 1) as i64
                    }
                    new_position = new_position % FULL_ROUND;
                    new_position = if new_position == 0 {
                        0
                    } else {
                        FULL_ROUND + new_position
                    };
                }
            }
            Direction::Right(value) => {
                new_position = position + value;
                if new_position > MAX_POSITION {
                    cross_zero_count = (new_position / FULL_ROUND) as i64;
                    new_position = new_position % FULL_ROUND;
                    dbg!(new_position);
                }
            }
        }
        (new_position, cross_zero_count)
    }
}

fn main() {
    let start_position = 50;
    let mut cross_zero_count_total = 0;
    let moves_file = File::open("input2");
    let moves = io::BufReader::new(moves_file.unwrap());

    let mut position = start_position;
    let mut cross_zero_count = 0;
    for m in moves.lines() {
        let current_move = Direction::parse_move(m.unwrap().as_str());
        (position, cross_zero_count) = current_move.adjust_position(position);
        cross_zero_count_total += cross_zero_count;
    }

    dbg!(position);
    println!("Password: {}", cross_zero_count_total)
}
