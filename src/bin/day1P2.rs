use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() -> io::Result<()> {
    let path = Path::new("day1P1.txt");
    let file = File::open(&path)?;
    let reader = io::BufReader::new(file);

    // i64 now because up and down can be much larger
    let mut absolute_pos: i64 = 50;
    let mut zero_count = 0;

    for line in reader.lines() {
        let instruction = line?;
        if instruction.trim().is_empty() {
            continue;
        }

         // direction first
         let direction = instruction.chars().next().unwrap();
         // Skip first char, parse rest as i64
         let amount: i64 = instruction[1..].parse().unwrap_or(0);

         match direction {
            'R' => {
           
                let new_pos = absolute_pos + amount;

                //  find how many multiples of 100 are in range, floor(new / 100) - floor(old / 100) gives this count
                let hits = new_pos.div_euclid(100) - absolute_pos.div_euclid(100);

                zero_count += hits;
                absolute_pos = new_pos;
            }
            'L' => {
                let new_pos = absolute_pos - amount;

           
                let hits = (absolute_pos - 1).div_euclid(100) - (new_pos - 1).div_euclid(100);
                
                zero_count += hits;
                absolute_pos = new_pos;
            }
            _ => eprintln!("Unknown direction: {}", direction),
        }

             

        }

    println!("The actual password is: {}", zero_count);

    Ok(())
    }



