/*
Well this challange is about reading the instructions of the input,
 line by line where possibly each line has one or more commands which is syntactically
 wrapped in square braces `[]`
This is all about buildig a ruleset of possible commands inside the square braces, which are:
`0-9`: any digit in that range functions as a addend
`*`: followed by a digit is a multiplicaton of the sum 
`/`: is a division of that sum by the digit that follows after slash
`->`: replacement where of everything that is on the left side of the arrow by the digita that is on the right side of the arrow
`oct`: convert the sum in the octal system
`bksp`: delete the last digit
 */


use std::fs;

const FILENAME: &str = "../input/day05.txt";

fn main() -> std::io::Result <()>{

    let text = fs::read_to_string(FILENAME);

    // for each line i need to do this:
    // 1. split by ` ` so i have a split of the commands
    // thus for each line there is an array of the commands
    // i could also remove the braces `[]``
    // for each line iter

    Ok(())
}