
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

    let high_result: u32 = find_top_three(&arr);
    println!("------------------------------");
    println!("Highest Result: {}", high_result);
    println!("==============================");

    println!("\n");

    let low_result: u32 = find_low_three(&arr);
    println!("------------------------------");
    println!("Lowest Result: {}", low_result);
    println!("==============================");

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

    println!("Highest 1st: #{}, freq={}", first.1, first.0);
    println!("Highest 2nd: #{}, freq={}", second.1, second.0);
    println!("Highest 3rd: #{}, freq={}", third.1, third.0);

    (first.1 * second.1 * third.1) as u32
}

/*
    Part 2 – Do the same with the least common frequencies.

    1st: #728, freq = 7
    2nd: #571, freq = 6
    3rd: #960, freq = 6

    Result: 399060480

    Now I need to do the opposite.

    Since I know the frequencies are 7, 6, and 6, I could initialize the first, second, and third variables with the lowest frequency:
    ```
        first = 6
        second = 6
        third = 6
    ```

    Then I would iterate through the array, but reverse the comparison from before. However, this would be a bad approach because I would be relying on prior knowledge of the input as a prerequisite for the algorithm. It wouldn't work with a different frequency distribution.

    Instead, I'll approach it the same way as before. While looking for the highest frequencies, I'll also look for the lowest ones. However, this isn't a good approach either, as it violates the Single Responsibility Principle.
    So this requires its own function even though this means there will initially be some code duplication, I'll accept that technical debt for now.

    To make the algorithm independent of the input data, I'll simply reverse the initialization of the three variables. Instead of initializing them to 0, I'll initialize them to the opposite extreme of the data type: its maximum value.
 */


fn find_low_three(arr: &[u16; 1000]) -> u32 {
    let mut first = (u16::MAX, 0);  // (frequency, number)
    let mut second = (u16::MAX, 0);
    let mut third = (u16::MAX, 0);

    for (number, &count) in arr.iter().enumerate() {

        if count == 0 {
            continue;
        }

        if count < first.0 {
            third = second;
            second = first;
            first = (count, number);
        } else if count < second.0 {
            third = second;
            second = (count, number);
        } else if count < third.0 {
            third = (count, number);
        }
    }

    println!("Lowest 1st: #{}, freq={}", first.1, first.0);
    println!("Lowest 2nd: #{}, freq={}", second.1, second.0);
    println!("Lowest 3rd: #{}, freq={}", third.1, third.0);

    (first.1 * second.1 * third.1) as u32
}