use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() -> io::Result<()> {
    let path = Path::new("day1P1.txt");
    let file = File::open(&path)?;
    let reader = io::BufReader::new(file);

    // dial at 50
    let mut current_pos: i32 = 50;
    let mut zero_count = 0;

    for line in reader.lines() {
        let instruction = line?;
        if instruction.trim().is_empty() {
            continue;
        }

         // direction first
         let direction = instruction.chars().next().unwrap();
         // Skip first char, parse rest as i32
         let amount: i32 = instruction[1..].parse().unwrap_or(0);

         match direction {
            'R' => {
                // right rotation: Add amount
                //  rem_euclid similar to  % modulus but no negatives
                current_pos = (current_pos + amount).rem_euclid(100);
            }
            'L' => {
                // left rotation: Subtract amount
                current_pos = (current_pos - amount).rem_euclid(100);
            }
            _ => eprintln!("Unknown direction: {}", direction),
        }

             // Check if the dial stopped at 0
        if current_pos == 0 {
            zero_count += 1;
        }
    }

    println!("The actual password is: {}", zero_count);

    Ok(())
}

