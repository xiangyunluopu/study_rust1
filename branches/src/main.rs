
fn main() {
    let days = [
        "first", "second", "third", "fourth", "fifth", "sixth",
        "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth"
    ];
    let gifts = [
        "partridge in a pear tree",
        "Two turtle doves",
        "Three French hens",
        "Four calling birds",
        "Five gold rings",
        "Six geese a-laying",
        "Seven swans a-swimming",
        "Eight maids a-milking",
        "Nine ladies dancing",
        "Ten lords a-leaping",
        "Eleven pipers piping",
        "Twelve drummers drumming"
    ];
   for index in 0..days.len() {
       println!("On the {} day of Christmas, my true love sent to me", days[index]);
       for gift_index in (0..=index).rev() {
           if index != 0 && gift_index == 0 {
               print!("And a ")
           } else if index == 0 {
               print!("A ")
           }
           println!("{}", gifts[gift_index]);
       }
       println!();
   }
}





/*
F(0) = 0
F(1) = 1
F(n) = F(n-1) + F(n-2)  （n ≥ 2）
2 = 1 + 0
3 = 2 + 1
*/
// use std::time::Instant;
//
// fn main() {
//     let n = 100;
//     let start = Instant::now();
//     let value = fib(n);
//     let duration = start.elapsed();
//     println!("{}", value);
//     println!("耗时:{:?}nm", duration.as_nanos());
// }
//
// fn fib(n: u32) -> u128 {
//     if n == 0 { return 0; }
//     if n == 1 { return 1; }
//     fib(n - 2) + fib(n - 1)
// }
// fn fibonacci(n: u32) -> u128 {
//     if n == 0 || n == 1 {
//         return n as u128;
//     }
//     let mut fn1:u128 = 1;
//     let mut fn2:u128 = 0;
//     let mut result:u128 = 1;
//     for _ in 2..n {
//         result = fn1 + fn2;
//         fn2 = fn1;
//         fn1 = result;
//     }
//     return result;
// }

// fn main() {
//     for number in (1..4).rev() {
//         println!("{number}!");
//     }
//     println!("LIFTOFF!!!");
// }

// use std::io;
//
// // 相互转换摄氏与华氏温度。
// fn main() {
//     println!("请问你是需要转换摄氏度还是华氏度，前者输1，后者输2");
//     let mut select = String::new();
//     io::stdin().read_line(&mut select).expect("输入异常");
//     let flag:u8 = select.trim().parse().expect("请输入1和2，不要输入其他的");
//
//     println!("请输入需要转换的数值");
//     let mut select = String::new();
//     io::stdin().read_line(&mut select).expect("输入异常");
//     let value:f64 = select.trim().parse().expect("错误");
//
//     let result:f64;
//     if flag == 1 {
//         //°F = °C × 9/5 + 32
//         result = value * (9.0/5.0) + 32.0;
//     } else if flag == 2 {
//         //°C = (°F - 32) × 5/9
//         result = (value - 32.0) * 5.0 / 9.0;
//     } else {
//         println!("请输入1和2，不要输入其他的");
//         return;
//     }
//     println!("转换后结果为：{}", result);
// }