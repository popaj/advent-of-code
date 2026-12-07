/*
   red (r) : 0
orange (o) : 1
yellow (y) : 2
 green (g) : 3
  blue (b) : 4
violet (v) : 5
---------------
6 letters


Well this is a banger already. I'm having a hard time understanding the challange.
As i understand its a way of finding the distance of each letter to its successor.
so a naive approach would be to walk the array as many times as there are different letters, in this case 6.
But then come the additional examples, to make it more "clear" and vvvvvv indicates to 35,
first i thoughtt tihs was a challange of figuring out what distance each letter mean, but 35/6 belongs to the set of real numbers. so this can't be it.
Now looking again at the input. Great, i have additional letters, in this case any letter of the alphabet could be there.
so i have to traverse the string while keeping memory of the letters passed. much like a putting letters on a stack and as soon as you have two of them, you'd remove both
but would have saved their distance as well.
i think i get it now, what alogorithm should solve this kind of problem.
the algorithm would be a data structure like maybe a map or a key value, where you store a character for example the letter `a` and the value of the count.
a distance tracker, which adds the total between leetter to the distance when the pairs get removed. But it is too much overhead of trying to remove pairs.
I just need to remember the the position of the last character for example f. as soon as i enounter another f i calculate the distance of these too regardig their current indexes and add it to the total number of distance variable.
so i need an array of size 26 as the latin alphabet has letters. then i'd initialize that array with -1 which is an indicator of no successor.
so as soon as i encounter that letter i check whether it has a successor if not i save the index.

the input is a textfile of lowkey letters. which i have to read and iterate character by character.


woooow i was so wrong. with the help of llm (claude) i now understand what the objective of this challange is:

also ich habe eine virtuelle strecke sich ständig wiederholender buchstaben roygbv der roboter steht auf dem ersten er dieser strecke. nun kommt mein Input ggrrogvobgovr... ich muss diesen input buchstaben für buchstaben als befehl lesen und jeweils zum nächsten symbol laufen auf diesem virtuellen pfad sich ständig wiederholendem muster und dabei die distanz zwischen diesen befehlen  kumulieren?

I  have a virtual track consisting of a continuously repeating sequence of letters, `roygbv roygbv roygbv ...``. The robot is positioned on the first r of this sequence.
Now I receive an input such as `ggrrogvobgovr....`` I need to interpret this input letter by letter as a sequence of commands, moving to the next matching symbol on the virtual track each time. In doing so, do I need to accumulate the distance travelled between each consecutive command?


Wor wrong i was, it actually is pretty simple.

roygbv roygbv roygbv ...

   red (r) : 0
orange (o) : 1
yellow (y) : 2
 green (g) : 3
  blue (b) : 4
violet (v) : 5

S↓/Z→	r (0)	o (1)	y (2)	g (3)	b (4)	v (5)
r (0)	  6  	  1	      2	      3	      4	      5
o (1)	  5  	  6	      1	      2	      3	      4
y (2)	  4  	  5	      6	      1	      2	      3
g (3)	  3  	  4	      5	      6	      1	      2
b (4)	  2  	  3	      4	      5	      6	      1
v (5)	  1  	  2	      3	      4	      5	      6


g (3)	  3  	  4	      5	      6	      1	      2
z-s =    0-3     1-3     3-2     3-3     3-4     3-5


r (0)	  6  	  1	      2	      3	      4	      5
z-s =    0-0     1-0     2-0     3-0     4-0     5-0

o (1)	  5  	  6	      1	      2	      3	      4
z-s =    0-1     1-1     2-1     3-1     4-1     5-1


destination - start:
  ? ∆ <= 0 => 6 - |∆|
  ? ∆ > 0 => ∆

*/

use std::fs;
use std::io;

const FILENAME: &str = "../input/day02.txt";
const LAP: usize = 6;
const MAX_DISTANCE_ORDER: [usize; LAP] = [0, 5, 4, 3, 2, 1];

fn color_index(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid color character in input: {}", c),
    }
}

fn get_delta(start: usize, destination: usize) -> u64 {
    if destination > start {
        (destination - start) as u64
    } else {
        (LAP - (start - destination)) as u64
    }
}

fn calculate_max_distance(frequency: &[u64; LAP]) -> u64 {
    let mut total: u64 = 0;
    let mut position: usize = 0;

    for &color in MAX_DISTANCE_ORDER.iter() {
        let count = frequency[color];

        if count == 0 {
            continue;
        }

        total += get_delta(position, color);
        total += (count - 1) * LAP as u64;

        position = color;
    }

    total
}

fn main() -> io::Result<()> {
    let contents = fs::read_to_string(FILENAME)?;

    let mut position: usize = 0;
    let mut distance: u64 = 0;
    let mut frequency = [0u64; LAP];

    for character in contents.chars().filter(|c| !c.is_whitespace()) {
        let destination = color_index(character);
        frequency[destination] += 1;

        distance += get_delta(position, destination);
        position = destination;
    }

    println!("Part 1 distance: {distance}");
    println!("Part 2 max distance: {}", calculate_max_distance(&frequency));

    Ok(())
}

/*
 Having finally figured that out, lets tackle part 2.
 As we always start from r we need to put the all occurring r in the first sequence.
 Afterwards, this line is important:
 r (0)	  6  	  1	      2	      3	      4	      5

 from the previous matrix:

 S↓/Z→	r (0)	o (1)	y (2)	g (3)	b (4)	v (5)
r (0)	  6  	  1	      2	      3	      4	      5
o (1)	  5  	  6	      1	      2	      3	      4
y (2)	  4  	  5	      6	      1	      2	      3
g (3)	  3  	  4	      5	      6	      1	      2
b (4)	  2  	  3	      4	      5	      6	      1
v (5)	  1  	  2	      3	      4	      5	      6

so this range of characters should b
rvbgyo

So i need to build a frequency table of the occuring string: complexity O(n)
and then build a string in this order, with the correct frequency
rvbgyo

No! I don't need to build the string, for what? Since i know the frequency i just caluclate the distance:

*/
