use std::fs::File;
use std::io::Read;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

// 1 thread
pub fn single_thread(file_path: &str) -> (Duration, usize) {
    let start = Instant::now();

    let mut file = File::open(file_path).expect("Failed to open file");
    let mut contents = String::new();

    file.read_to_string(&mut contents)
        .expect("Failed to read file");

    let count = contents.lines().count();

    (start.elapsed(), count)
}

// 2 thread
pub fn two_threads(file_path: &str) -> (Duration, usize) {
    let start = Instant::now();

    let (tx, rx) = mpsc::channel();

    // Thread 1: read
    let path = file_path.to_string();
    let reader = thread::spawn(move || {
        let mut file = File::open(path).expect("Failed to open file");
        let mut contents = String::new();

        file.read_to_string(&mut contents)
            .expect("Failed to read file");

        contents.lines().for_each(|line| {
            tx.send(line.to_string()).unwrap();
        });
    });

    // Thread 2: process 
    let processor = thread::spawn(move || {
        rx.iter().count()
    });

    reader.join().unwrap();
    let count = processor.join().unwrap();

    (start.elapsed(), count)
}
