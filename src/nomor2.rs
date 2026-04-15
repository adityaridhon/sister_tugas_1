use std::fs::File;
use std::io::Read;
use std::thread;
use std::time::{Duration, Instant};

pub fn multi_threads(file_path: &str, num_threads: usize) -> (Duration, usize) {
    let start = Instant::now();

    let mut file = File::open(file_path).expect("Failed to open file");
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();

    let lines: Vec<String> = contents
        .lines()
        .map(|line| line.to_string())
        .collect();

    let total_lines = lines.len();
    let chunk_size = total_lines / num_threads;

    let handles: Vec<_> = (0..num_threads)
        .map(|i| {
            let start_idx = i * chunk_size;
            let end_idx = if i == num_threads - 1 {
                total_lines
            } else {
                (i + 1) * chunk_size
            };

            let chunk = lines[start_idx..end_idx].to_vec();

            thread::spawn(move || {
                chunk.len() 
            })
        })
        .collect();

    let total: usize = handles
        .into_iter()
        .map(|h| h.join().unwrap())
        .sum();

    (start.elapsed(), total)
}