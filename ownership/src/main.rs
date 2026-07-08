// fn main() {
//     let str1 = "hello world";
//     let str2 = &str1[..2];
//     println!("str1={} str2={}", str1, str2);
// }

// fn main() {
//     let mut s = String::from("hello world");
//
//     let word = first_word(&s);
//
//     s.clear(); // 错误！
//
//     println!("the first word is: {word}");
// }
// fn first_word(s: &String) -> &str {
//     let bytes = s.as_bytes();
//
//     for (i, &item) in bytes.iter().enumerate() {
//         if item == b' ' {
//             return &s[0..i];
//         }
//     }
//
//     &s[..]
// }

// fn main() {
//     let str = "hello, 世界";
//     let string = String::from(str);
//
//     let range_str = &str[0..2];
//     let range_string = &string[..8];
//     println!("{}", range_str);
//     println!("{}", range_string);
// }

// fn main() {
//     println!("{}", first_word(&String::from(" ")));
// }
//
// fn first_word(s: &String) -> usize {
//     let bytes = s.as_bytes();
//
//     for (i, &item) in bytes.iter().enumerate() {
//         if item == b' ' {
//             return i;
//         }
//     }
//
//     s.len()
// }

fn main() {
    let a = [1, 2, 3, 4, 5];
    let slice = &a[1..3];
    assert_eq!(slice, &[2, 3]);
}