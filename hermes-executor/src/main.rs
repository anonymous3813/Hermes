mod tools;

use tokio::time::{ Duration, Sleep, sleep };

#[tokio::main]
async fn main() {
    println!("Starting");

    fibonacci(42);
    println!("The tasks have been assigned");

    let (_, _) = tokio::join!(task_1(), task_2());

    println!("all done");
    
    
}

fn fibonacci(n: u64) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

async fn task_1() {
    println!("task 1 starting");
    sleep(Duration::from_secs(1)).await;
    println!("done with task 1");
}

async fn task_2() {
    println!("starting task 2");
    fibonacci(43);
    println!("done with task 2");
}
