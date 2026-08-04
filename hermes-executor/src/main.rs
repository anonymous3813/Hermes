mod tools;

use tokio::time::{ Duration, Sleep, sleep };

#[tokio::main]
async fn main() {
    println!("Counter: Order received!");

    let grind_task = tokio::task::spawn(grind_beans());
    let steam_task = tokio::task::spawn(steam_milk());

    let (_, _) = tokio::join!(steam_task, grind_task);

    println!("Counter: Customer paid and left the register!");
    println!("Barista: Order complete!");
    random();
    
}

fn random() {
    print!("nah");
}

async fn grind_beans() {
    println!("Starting grinding");
    sleep(Duration::from_secs(2)).await;
    println!("Done grinding");
}

async fn steam_milk() {
    println!("Starting steaming");
    println!("Done steaming");
}
