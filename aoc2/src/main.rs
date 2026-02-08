fn get_silly_ids_v1(lower_id: u64, higher_id: u64) -> Vec<u64> {
    let mut silly_ids = Vec::new();
    for id in lower_id..higher_id + 1 {
        let id_string = id.to_string();
        let id_str_len = id_string.len() as i64;
        if id_str_len % 2 == 0 {
            let middle = (id_str_len / 2) as usize;
            let id_str_ref = id_string.as_str();
            let first_part = &id_str_ref[0..middle];
            let second_part = &id_str_ref[middle..];
            if first_part == second_part {
                silly_ids.push(id);
            }
        }
    }
    silly_ids
}

fn get_silly_ids_v2(lower_id: u64, higher_id: u64) -> Vec<u64> {
    let mut silly_ids = Vec::new();
    for id in lower_id..higher_id + 1 {
        let id_string = id.to_string();
        let id_str_len = id_string.len() as i64;
        for subsize in 1..id_str_len {
            let substring = &id_string[0..subsize as usize];
            if id_string.replace(substring, "").is_empty() {
                silly_ids.push(id);
                break;
            }
        }
    }
    silly_ids
}

fn main() {
    let input = "959516-995437,389276443-389465477,683-1336,15687-26722,91613-136893,4-18,6736-12582,92850684-93066214,65-101,6868676926-6868700146,535033-570760,826141-957696,365650-534331,1502-2812,309789-352254,79110404-79172400,18286593-18485520,34376-65398,26-63,3333208697-3333457635,202007-307147,1859689-1936942,9959142-10053234,2318919-2420944,5142771457-5142940464,1036065-1206184,46314118-46413048,3367-6093,237-481,591751-793578";
    // let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";
    let id_ranges: Vec<&str> = input.split(",").collect();
    let mut all_silly_ids: Vec<u64> = Vec::new();

    for range_str in id_ranges.iter() {
        let mut iterator = range_str.split("-");
        let lower_id: u64 = iterator.next().unwrap().parse().unwrap();
        let higher_id: u64 = iterator.next().unwrap().parse().unwrap();
        let silly_ids: Vec<u64> = get_silly_ids_v2(lower_id, higher_id);
        all_silly_ids.extend(silly_ids.iter());
    }

    let mut sum: u64 = 0;
    for id in all_silly_ids.iter() {
        sum += *id as u64;
    }
    dbg!(sum);
}