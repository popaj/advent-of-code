/*

  So the elf has set up a list of the barcoes. Each barcode one line.
  The barcodes follow this pattern:`roygbv`
  r: red
  o: orange
  y: yellow
  g: green
  b: blue
  v: violet
  ?: invalid


  Having read the instructions I figur out that the gratest challange is understanding the challange in the first place.
  The printer charges per instruction and not per print. Hm.
  Having had a look at the input, I see that there are eight character barcodes and then also such with just two charcter e.g. `rg``
  but no questionmarks. Should I assume that the rest of the barcode is `?`and thus `rg??????` or is it just a short barcode?
  
  Having read the last sentence gives me a clue to what is asked here:
  > Figure out the fewest number of instructions required to reprint each barcode in the list
    What is the total number of required instructions?

  With this hint, i known that i have to find repetitions and put them together, as the printer repeats the instruction until finish.


  I need to understand the examples first:
  > The barcode o??v???y requires a minimum of five instructions to reproduce, such as ovyvo. 
    These instructions would cause the barcode printer to produce ovyvoovy.

    It requires 5 instructions to tell the correct repeatable line of characters. if there wasn't a y
    at the end it would required only only two two instructions `ov`

    idx: 0 1 2 3 4 5 6 7
    i/o: o · · v · · · y
     k5: y: 8 % 5 = 3
         o v y v y o v y
         o v y v o o v y

         v: 4 % 5 = 0
          


  > The barcode ??bg?v?? requires a minimum of four instructions; one way to do this is with bvbg, producing bvbgbvbg.

  > The barcode ??b????? requires a minimum of one instruction, b, which produces bbbbbbbb.


 */

use std::fs;

const FILENAME: &str = "../input/day04.txt";

fn main() -> std::io::Result<()>{
    let text = fs::read_to_string(FILENAME)?;

    let mut k_sum: usize = 0;

    for line in text.lines(){
        // line is a &str, one barcode
        k_sum += calculate_smallest_k(line);
    }

    let whole_barcode: String = text.lines().collect();
    let smallest_k = calculate_smallest_k(&whole_barcode);

    println!("The sum of the smallest k's: {k_sum}");
    println!("The k of the whole input is: {smallest_k}");

    Ok(())
}

fn calculate_smallest_k(barcode: &str) -> usize{
    let n = barcode.len();

    for k in 1..=n {
        if k_works(barcode, k){
            return k;
        }
    }

    n
}


fn k_works(barcode: &str, k: usize) -> bool {
    let mut boxes: Vec<Option<char>> = vec![None; k];

    for (idx, c) in barcode.chars().enumerate() {
        if c == '?' {
            continue;
        }

        let lookout_box_idx = idx % k;

        match boxes[lookout_box_idx] {
            None => boxes[lookout_box_idx] = Some(c),
            Some(existing) => {
                if existing != c {
                    return false;
                }

            }
        }
    }

    true
}