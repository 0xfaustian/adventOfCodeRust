use std::fs;
use std::path::Path;

fn main() -> std::io::Result<()> {
   
    let path = Path::new("day2P1.txt");
    let content = fs::read_to_string(path)?;
    
    // The input format is "start-end,start-end,..."
    // We clean up newlines/spaces and split by comma
    let ranges: Vec<(u64, u64)> = content
        .replace('\n', "")
        .replace("input example ", "") // Remove "input example" prefix if present
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|s| {
            let parts: Vec<&str> = s.trim().split('-').collect();
            let start = parts[0].parse::<u64>().expect("Invalid start number");
            let end = parts[1].parse::<u64>().expect("Invalid end number");
            (start, end)
        })
        .collect();

    // Find max bound
    let max_limit = ranges.iter().map(|&(_, end)| end).max().unwrap_or(0);

    let mut total_sum: u64 = 0;

    // generate possible invalid numbers
    // We try S lengths from 1 up to 6 since max is 10 digits (must be repeating)
    for len in 1..=6 {
        // Calculate bounds for S. 
        // e.g., len 2 means S is 10..99
        let start_s = 10_u64.pow(len - 1);
        let end_s = 10_u64.pow(len) - 1;

        for s in start_s..=end_s {
            // Construct the candidate: S * 10^len + S
            // e.g., S=12 (len 2) -> 12 * 100 + 12 = 1212
            let candidate = s * 10_u64.pow(len) + s;

            // Optimization: Stop this length if we exceed max possible input
            if candidate > max_limit {
                break;
            }

            // check if candidate exists in ranges
            let in_range = ranges.iter().any(|&(start, end)| {
                candidate >= start && candidate <= end
            });

            if in_range {
                total_sum += candidate;
            }
        }
    }

    println!("The sum of all invalid IDs is: {}", total_sum);

    Ok(())
}
