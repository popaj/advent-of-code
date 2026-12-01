
/*
    The idea for the first solution:
    Having seen the input, which basically consists of three-digit numbers, I'd create an array of length 1000, with indexes from 0 to 999.

    Then I'd iterate through the file and increase the value at the corresponding array index for each number.

    For example, if I have the number 369, I'd increase the value at that position by one.

    The second part is actually the solution.
    To find the three highest occurrences, I could sort the array. However, that would take O(n log n) time, which isn't the preferred approach.

    Instead, I'd iterate through the array and keep track of the three highest values using three indicators, which are initialized to 0:
    ```
        first = 0;
        second = 0;
        third = 0;
    ```

    For each number I visit, I'd compare it against the indicators, starting with the highest and stopping when a match is found.
    ```
    if (arr[i] > first);
        first = arr[i];
        continue;

    if (arr[i] > second);
        second = arr[i];
        continue;

    if (arr[i] > third);
        third = arr[i];
        continue;
    ```

    In the end, return:
 */


use std::fs::File;
use std::io::{BufRead, BufReader};

//const INPUT: &str = include_str!("../input/day01.txt");

fn main() -> std::io::Result<()> {
    let file = File::open("../input/day01.txt")?;
    let reader = BufReader::new(file);

    // let arr: [u16; 1000] = std::array::from_fn(|i| i as u16);
    let mut arr: [u16; 1000] = [0; 1000];    

    for line in reader.lines() {
        let number: usize = line?.trim().parse()
            .expect("Invalid number");

        arr[number] += 1;
    }

    let result: u32 = find_top_three(&arr);

    println!("Result: {}", result);

    Ok(())
    
}

fn find_top_three(arr: &[u16; 1000]) -> u32 {
    let mut first = (0, 0);  // (frequency, number)
    let mut second = (0, 0);
    let mut third = (0, 0);

    for (number, &count) in arr.iter().enumerate() {
        if count > first.0 {
            third = second;
            second = first;
            first = (count, number);
        } else if count > second.0 {
            third = second;
            second = (count, number);
        } else if count > third.0 {
            third = (count, number);
        }
    }

    (first.1 * second.1 * third.1) as u32
}