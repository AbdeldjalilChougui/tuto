extern crate rand;
#[macro_use]
extern crate serde_derive;

mod playout;
mod taskrisein;
mod risein;

use std::io;
use std::fs::File;
use std::io::prelude::*;
use std::env;
use std::collections::HashMap;
use rand::Rng;

struct Color {
    red: u8,
    green: u8,
    blue: u8,
}

fn main() {
    println!("Hello, world!");

    let mut x = 4;
    println!("X is {}", x);

    x = x + 1;

    println!("X is {}", x);


    let y = 4;
    println!("Y is {}", y);

    {
        let y = y - 1;
        println!("Y is {}", y);
    }

    let y = y + 1;
    println!("Y is {}", y);

    let x = "Hello Rusteceans";
    println!("{}", x);


    const PRICING: u32 = 100000;
    println!("PRICING is {} Dollars", PRICING);

    let a: i8 = 1;
    let b: i16 = -2;
    let c: i32 = 3;
    let e: i64 = 4;
    let f: i128 = 5;

    let g: u8 = 6;
    let h: u16 = 7;
    let i: u32 = 8;
    let j: u64 = 9;
    let k: u128 = 10;

    let l: f32 = 11.5;
    let m: f64 = 12.3;

    let absent: bool = false;

    let char: char = 'a';

    println!("a is {}, and b is {}, and c is {}, and e is {}, and fis {}", a, b, c, e, f);
    println!("g is {}, and h is {}, and i is {}, and j is {}, and k is {}", g, h, i, j, k);

    println!("l is {}, and m is {}", l, m);
    
    println!("absent is {}", absent);
    println!("char is {}", char);


    let mut tuple = (1, true, 's');
    println!("tuple is {}, {}, {}", tuple.0, tuple.1, tuple.2);
    tuple.0 = 15;
    println!("changed first element in tuple is {}", tuple.0);

    let mut arr = [1, 2, 3, 4, 5];
    println!("arr is {:?}", arr);
    arr[2] = 100;
    println!("arr is {:?}", arr);

    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    println!("arr is {:?}", arr);

    let x: u8 = 4;
    let y = x;
    println!("x is {}, and y is {}", x, y);


    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");
    println!("you entered: {}", input.trim());


    let x = 25.5f32;
    let y = 25_i32;
    println!("x is {}, and y is {}", x, y);

    let x = 127_000i64;
    let y = 10 as i32;
    println!("x is {}, and y is {}", x, y);

    let z = x / y as i64;
    println!("z is {}", z);

    let x = (i32::MAX as i64) + 1;
    let y = 10_i32;
    let z = x as i32 / y;
    println!("Overflowed z is {}", z);

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read line");
    let num: i32 = input.trim().parse().expect("failed to parse");
    println!("you entered: {}", num + 2);

    test_one();
    add_numbers(5, 55);

    let number = {
        let x = 3;
        x + 1
    };

    println!("{}", number);

    let result = test_add_number(5, 55);

    println!("result is {}", result);

    let mut n = 0;

    loop {
        n += 1;

        if n == 2 {
            continue;
        }

        if n > 5 {
            break;
        }

        println!("n is : {}", n);
    }

    let mut n = 0;

    while n < 50 {
        n += 1;

        if n % 5 == 0 {
            println!("n is : {}", n);
        }
    }

    let numbers = 1..11;

    for i in numbers {
        println!("looping {}", i);
    }

    let animals = vec!["Rabbit", "Dog", "Cat", "Lion"];

    for (index, a) in animals.iter().enumerate() {
        println!("index of {} is : {}", a, index);
    }

    enum Direction {
        North,
        South,
        East,
        West,
    }

    let dir:Direction = Direction::North;

    match dir {
        Direction::North => println!("going north"),
        Direction::South => println!("going south"),
        Direction::East => println!("going east"),
        Direction::West => println!("going west"),
        _ => println!("invalid direction"),
    }

    println!("{}", animals[0]);

    let tuple = (20, true, "ok", (7, 8, 2));

    println!("{}", (tuple.3).1);

    let (a, b, c, d) = tuple;

    println!("a is : {}", a);
    println!("b is : {}", b);
    println!("c is : {}", c);
    println!("d.1 is : {}", d.1);

    shadowing();

    let mut x = 1111;
    let xr = &mut x;

    *xr += 9;
    
    println!("X is : {}", x);

    let mut bg = Color { red: 255, green: 70, blue: 85 };

    println!("{}, {}, {}", bg.red, bg.green, bg.blue);

    bg.blue = 0;
    println!("after changing blue : {}, {}, {}", bg.red, bg.green, bg.blue);

    struct ColorTuple (u8, u8, u8);

    let mut red = ColorTuple(255, 0, 0);
    println!("red is : {}, {}, {}", red.0, red.1, red.2);

    red.0 = 200;
    println!("after changing red : {}, {}, {}", red.0, red.1, red.2);

    print_color(&bg);
    print_color(&bg);

    bg.print_color();
    println!("{}", bg.is_colored());

    let my_string = String::from("Hi from rust this is me");
    println!("{}", my_string);
    println!("length : {}", my_string.len());
    println!("capacity : {}", my_string.capacity());
    println!("is empty? : {}", my_string.is_empty());
    println!("contains 'Hi' ? : {}", my_string.contains("Hi"));
    println!("starts with 'me' ? : {}", my_string.starts_with("me"));
    println!("ends with 'me' ? : {}", my_string.ends_with("me"));
    println!("to upper case : {}", my_string.to_uppercase());
    println!("to lower case : {}", my_string.to_lowercase());
    println!("to string slice from index 5 : {}", &my_string[5..]);
    for token in my_string.split_whitespace() {
        println!("{}", token);
    }

    let person = Person {
        name: String::from("Luigi"),
        age: 25,
    };

    println!("{}", person.to_string());

    let mut v1:Vec<i32> = Vec::new();

    v1.push(1);
    v1.push(2);
    v1.push(3);
    v1.push(4);
    v1.push(5);
    println!("{:?}", v1);

    let mut v2 = vec![1, 2, 3, 4, 5];
    v2.push(10);
    v2.remove(2);
    println!("{:?}", v2);

    for (index, value) in v2.iter().enumerate() {
        println!("{} : {}", index, value);
    }

    let mut file = File::open("file.txt").expect(" file not found");
    let mut contents = String::new();
    file.read_to_string(&mut contents).expect(" something went wrong");
    println!("{}", contents);


    let args: Vec<String> = env::args().collect();
    for arguments in args.iter() {
        println!("{}", arguments);
    }

    let mut file = File::create("file2.txt").expect(" file not created");
    file.write_all(b"My new file as txt ").expect(" something went wrong");

    let imad = Person { name: String::from("Imad"), age: 30 };
    let aymen = Person { name: String::from("Aymen"), age: 2 };
    
    imad.sing();
    println!("{}", imad.can_sing());

    println!("{}", aymen.can_sing());

    let number = 15;

    match number {
        1 => println!("one"),
        2 => println!("two"),
        3..=9 => println!("three to nine"),
        10 | 11 | 12 => println!("ten to twelve"),
        _ => println!("other"),
    }


    let mut input = String::new();

    match io::stdin().read_line(&mut input) {
        Ok(_) => println!("you entered: {}", input.trim()),
        Err(e) => println!("error: {}", e),
    }

    let mut marks = HashMap::new();

    marks.insert("Web Dev", 19);
    marks.insert("Python", 20);
    marks.insert("Django", 18);
    marks.insert("GoLang", 21);
    marks.insert("Rust", 19);
    marks.insert("C++", 19);

    println!(" modules i studied : {}", marks.len());

    match marks.get("Rust") {
        Some(mark) => println!("you got in Rust : {} ", mark),
        None => println!("Rust is not in the map"),
    }

    marks.remove("C++");
    for (key, value) in &marks {
        println!("{} : {}", key, value);
    }

    println!(" Did you studied C++? : {}", marks.contains_key("C++"));

    let number = rand::rng().random_range(1..100);
    println!("random number : {}", number);

    let boolean = rand::rng().random_bool(0.9);
    println!("random boolean : {}", boolean);

    {
        let mut my_str = String::from("Hello, Everyone");
        println!(" my_str : {}", my_str.replace("Everyone", "Rusteceans"));

        for line in my_str.lines() {
            println!("line : {}", line);
        }

        let words:Vec<&str> = my_str.split(" ").collect();
        println!("words : {:?}", words);

        let mut my_str2 = String::from("Hello,              \t\t\n");
        println!(" my_str2 : {}", my_str2.trim());

        match my_str.chars().nth(4) {
            Some(c) => println!("the 5th char is : {}", c),
            None => println!("there is no 5th char"),
        }
    }

    playout::test_print();

    let string1 = String::from("Hello");
    let string2 = String::from(" World");

    let new_str = taskrisein::concatenate_strings(&string1, &string2);

    println!("{}", new_str);


    risein::riseIn::greet(None);
    risein::riseIn::divide_result();


    risein::riseIn::calculator::main_job();
}


#[cfg(test)]
mod main_tests {
    #[test]
    fn basic_test() {
        assert!(1 == 1);
        assert_eq!(2, 1 + 1);
        assert_ne!(2, 2 + 1);
    }

    #[test]
    #[should_panic]
    fn basic_panic_test() {
        assert!(1 == 1);
        panic!("Oh No");
    }

    #[test]
    #[ignore = "Ignored by me"]
    fn basic_ignore_test() {
        assert!(1 == 1);
        panic!("Oh No");
    }

    #[test]
    fn test_outer_mod() {
        assert_eq!(super::give_two(), 1 + 1);
    }

    #[test]
    fn test_outer_struct() {
        let c = super::Color{blue: 200, green: 250, red: 200};

        assert_eq!(c.is_colored(), true);

        let c = super::Color{blue: 100, green: 250, red: 200};

        assert_eq!(c.is_colored(), false);
    }
}


fn give_two() -> i32 {
    2
}


struct Person {
    name: String,
    age: u8,
}

trait HasVoiceBox {
    fn sing(&self);

    fn can_sing (&self) -> bool;
}

impl HasVoiceBox for Person {
    fn sing(&self) {
        println!("{} is singing", self.name);
    }

    fn can_sing(&self) -> bool {
        if self.age > 4 {
            return true;
        } 
        return false
    }
}

impl ToString for Person {
    fn to_string(&self) -> String {
        format!("{} is {} years old", self.name, self.age)
    }
}

impl Color {
    fn print_color(&self) {
        println!("impl says : red : {}, green : {}, blue : {}", self.red, self.green, self.blue);
    }

    fn is_colored(&self) -> bool {
        self.red == self.blue
    }
}

fn print_color (c: &Color) {
    println!("print_color : red is : {}, green is : {}, blue is : {}", c.red, c.green, c.blue);
}

fn shadowing() {
    let mut x = 10;

    {
        x = 15;
    }

    println!("x is : {}", x);

    let y = 10;

    {
        let y = 15;
        println!("shadow y is : {}", y);
    }

    println!("y is : {}", y);
}

fn test_one () {
    println!("Test one function");
}

fn add_numbers (x: i32, y: i32) {
    println!("x + y = {}", x + y);
}

fn test_add_number (x: i32, y: i32) -> i32 {
    let result = x + y;
    if result > 10 {
        return result - 10;
    } else if result == 10 {
        return 0;
    } 

    result
}
    