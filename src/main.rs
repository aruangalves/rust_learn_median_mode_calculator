use std::collections::HashMap;

fn main() {
    let mut numbers = vec![-5, 10, -3, 0, -1, 500, 2, 7, 20, 7, 11, 11];

    numbers.sort();

    println!("These are the sorted numbers of the program:");
    for &num in &numbers {
        print!("{} ", num);
    }
    println!();

    //calculate median
    let length = numbers.len();
    let middle = length / 2;
    let before = middle - 1;

    if length % 2 == 0 {
        let result: f32 = (numbers[before] as f32 + numbers[middle] as f32) / 2.0;
        println!("The median is {}", result);
    } else {
        println!("The median is {}", numbers[middle]);
    }

    //hash to store each unique number from vec
    //and store the occurrence amount
    let mut occurrence: HashMap<i32, u32> = HashMap::new();

    for &num in &numbers {
        let count = occurrence.entry(num).or_insert(0);
        *count += 1;
    }

    let mut highest: u32 = 0;

    for value in occurrence.values() {
        if *value > highest {
            highest = *value;
        }
    }

    print!("These are the numbers with mode {}: ", highest);

    let mut count: u32 = 0;
    let mut multimodal: u32 = 0;

    for value in occurrence.values() {
        if *value == highest {
            multimodal += 1;
        }
    }

    for (key, value) in &occurrence {
        if *value == highest {
            count += 1;
            if count == multimodal {
                print!("{}.", key);
            } else {
                print!("{}, ", key);
            }
        }
    }
}
