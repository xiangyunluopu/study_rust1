use std::cmp::Ordering;
use std::io;
use rand::Rng;

fn main() {
    println!("Guess the number!");
    println!("Please input your guess.");
    let mut count:u32 = 0;
    // 生产一个随机数[1..=100]
    // let secret_number = rand::thread_rng().gen_range(1..=100);
    let secret_number = rand::rng().random_range(1..=100);
    loop {
        let mut guess = String::new();

        // 获取输入并从String转换成u32
        let guess_num: u32 = match io::stdin()
            .read_line(&mut guess) {
            Ok(_) => guess.trim().parse::<u32>().unwrap_or_else(|_| {
                println!("Please type a number!");
                0
            }),
            Err(_) => {
                println!("Failed to read line");
                0
            }
        };
        if guess_num == 0 {
            println!("Please input a number!");
            continue;
        }
        count += 1;
        match guess_num.cmp(&secret_number) {
            Ordering::Less => {println!("Too small!");}
            Ordering::Equal => {
                println!("You win!");
                println!("number of guesses: {count}");
                break;
            }
            Ordering::Greater => {println!("Too big!");}
        }
    }
}
