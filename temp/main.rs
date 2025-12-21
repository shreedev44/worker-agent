use std::{thread, time::Duration};

fn main() {
    println!("Hello there");
    thread::sleep(Duration::from_millis(2000));
    println!("Hi there")
}

