mod nomor1;
mod nomor2;

// Main prog
fn main() {
    let file_path = "../dataset/movie_review.csv";

    let (t1, c1) = nomor1::single_thread(file_path);
    let (t2, c2) = nomor1::two_threads (file_path);
    let (t3, c3) = nomor2::multi_threads(file_path, 4);

    println!("nomor 1: Perbandingan 2 metode (single dan 2 thread untk baca dan tampil300k dataset csv)");
    println!("Single Thread waktu: {:?}, \ntotal baris: {}", t1, c1);
    println!("2 Thread waktu: {:?}, \ntotal baris: {}", t2, c2);
    println!("---------------------------------------");
    println!("nmor 2: Penggunaan multi thread (4 thread) untuk baca dan proses dataset csv");
    println!("Multi Thread (4 thread) waktu: {:?}, \ntotal baris: {}", t3, c3);
}