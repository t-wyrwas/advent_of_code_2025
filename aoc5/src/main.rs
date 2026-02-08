use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};

struct IdRange {
    lower: usize,
    higher: usize,
}

impl IdRange {
    fn from_str(input: &str) -> IdRange {
        let bounds_strs: Vec<&str> = input.split('-').collect();
        let lower_bound: usize = bounds_strs
            .get(0)
            .expect("Expects lower bound")
            .parse::<usize>()
            .expect("Expects usize representation");
        let higher_bound: usize = bounds_strs
            .get(1)
            .expect("Expects higher bound")
            .parse::<usize>()
            .expect("Expects usize representation");
        IdRange {
            lower: lower_bound,
            higher: higher_bound,
        }
    }

    fn from(other: &IdRange) -> IdRange {
        IdRange {
            lower: other.lower,
            higher: other.higher,
        }
    }

    fn overlaps_with(&self, other: &IdRange) -> bool {
        let lower_bound_overlaps = self.lower >= other.lower && self.lower <= other.higher;
        let higher_bound_overlaps = self.higher >= other.lower && self.higher <= other.higher;
        let lower_bound_overlaps_2 = other.lower >= self.lower && other.lower <= self.higher;
        let higher_bound_overlaps_2 = other.higher >= self.lower && other.higher <= self.higher;
        lower_bound_overlaps
            || higher_bound_overlaps
            || lower_bound_overlaps_2
            || higher_bound_overlaps_2
    }

    fn merge_with(&self, other: &IdRange) -> IdRange {
        let new_lower = if self.lower < other.lower {
            self.lower
        } else {
            other.lower
        };
        let new_higher = if self.higher > other.higher {
            self.higher
        } else {
            other.higher
        };
        IdRange {
            lower: new_lower,
            higher: new_higher,
        }
    }
}

fn how_many_fresh_products(products_ids: &Vec<usize>, fresh_ranges: &Vec<IdRange>) -> u32 {
    let mut fresh_product_ids: HashSet<usize> = HashSet::new();
    for prod_id in products_ids.iter() {
        for range in fresh_ranges.iter() {
            if *prod_id >= range.lower && *prod_id <= range.higher {
                // todo WHY?
                fresh_product_ids.insert(*prod_id);
            }
        }
    }
    fresh_product_ids.len() as u32
}

fn merge_all_overlapping_ranges(fresh_ranges: &Vec<IdRange>) -> Vec<IdRange> {
    let mut merged_ranges: Vec<IdRange> = Vec::new();
    for range in fresh_ranges.iter() {
        let overlapping_range = merged_ranges
            .iter_mut()
            .filter(|r| r.overlaps_with(&range))
            .next();
        if let Some(overlapping_range) = overlapping_range {
            *overlapping_range = overlapping_range.merge_with(range);
        } else {
            merged_ranges.push(IdRange::from(&range));
        }
    }
    merged_ranges
}

fn get_all_distinct_ids(fresh_ranges: &Vec<IdRange>) -> u64 {
    let mut total_count: u64;
    let mut prev_count: u64 = 0;
    let mut merged_ranges: Vec<IdRange> = merge_all_overlapping_ranges(fresh_ranges);
    let mut iter_count = 0;
    loop {
        iter_count += 1;
        merged_ranges = merge_all_overlapping_ranges(&merged_ranges);
        total_count = merged_ranges
            .iter()
            .map(|x| x.higher - x.lower + 1)
            .reduce(|x, y| x + y)
            .expect("bla") as u64;
        if total_count == prev_count {
            break;
        }
        prev_count = total_count;
    }
    dbg!(iter_count);
    total_count as u64
}

fn main() {
    println!("Hello, world!");
    let input = File::open("input2");
    let reader = BufReader::new(input.expect("Expects file!"));
    let mut part: u8 = 1;
    let mut fresh_ranges: Vec<IdRange> = Vec::new();
    let mut products_ids: Vec<usize> = Vec::new();

    for newline in reader.lines() {
        if let Ok(line) = newline {
            if line.is_empty() {
                part = 2;
                continue;
            }
            if part == 1 {
                fresh_ranges.push(IdRange::from_str(&line));
            } else {
                products_ids.push(line.parse::<usize>().unwrap());
            }
        } else {
            panic!("Something went wrong");
        }
    }

    let count = how_many_fresh_products(&products_ids, &fresh_ranges);
    dbg!(count);

    let fresh_id_count = get_all_distinct_ids(&fresh_ranges);
    dbg!(fresh_id_count);
}
