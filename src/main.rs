use std::{thread, time::Duration};
use rand::RngExt;

fn selection_sort(v: &mut Vec<i32>){
    let n= v.len();

    print!("\x1B[2J\x1B[H");
    draw(v, n);
    for i in 0..(n - 1) {
        let mut min_index = i;
        //println!("current: {i}");

        for j in (i+1)..n {
            if v[j] < v[min_index] {
                min_index = j;
            }
        }

        if min_index != i {
            (v[i], v[min_index]) = (v[min_index], v[i]);
        }
    
    //println!("sorted vector: {:?}", v);
        print!("\x1B[2J\x1B[H");
        draw(v, i);
        thread::sleep(Duration::from_millis(400));
    }
    print!("\x1B[2J\x1B[H");
    draw(v, n);
    thread::sleep(Duration::from_millis(400));    
}

fn draw(v: &[i32], sorted: usize) {
    for (idx,x) in v.iter().enumerate() {
        let bar = "█".repeat(*x as usize);
        let mut color = "\x1B";
        if idx < sorted {
            color = "\x1B[32m";
        } else if idx == sorted {
            color = "\x1B[0;33m";
        }
        
        println!("{color}{bar} {x}\x1B[0m");
    }
}


fn main() {
    //let mut xs = vec![1i32,15,9,3,14,12,5,6,2,7,16,8];
    let mut xs = vec![];
    let mut n = 0;
    while n < 20{
        let random_number = rand::rng().random_range(1..=20);
        if !xs.contains(&random_number){
            xs.push(random_number);
            n += 1;
        }
    }
    
    println!("vector: {:?}", &xs);
    selection_sort(&mut xs);
}
