#![allow(dead_code)]

extern crate regex;
extern crate reqwest;
extern crate serde_json;
extern crate serde;


use regex::Regex;
use std::process::Command;

use serde_json::Value as JsonValue;


#[derive(Serialize, Deserialize)]
struct Person {
    name: String,
    age: i16,
    is_male: bool,
}

enum Day {
    Monday, Tuesday, Wednesday, Thursday, Friday, Saturday, Sunday
}

impl Day {
    fn is_weekday (&self) -> bool {
        match self {
            Day::Friday | Day::Saturday => return false,
            _ => return true,
        }
    }
}

pub fn test_print() {
    println!("Hello i arrived here");

    let re = Regex::new(r"\w{5}").unwrap();

    let text = "testing";

    println!("{} Is match ? {}", text, re.is_match(text));

    match re.captures(text) {
        Some(caps) => println!("Found match {}", caps.get(0).unwrap().as_str()),
        None => println!("No match found..."),
    }

    println!("The char of index 8 is : {}", match text.chars().nth(5) {
        Some(c) => c.to_string(),
        None => "No char found".to_string(),
    });


    let d = Day::Sunday;
    println!("Day is weekday : {}", d.is_weekday());

    let mut cmd = Command::new("python");

    cmd.arg("test.py");

    match cmd.output() {
        Ok(o) => {
            unsafe {
                println!("{}", String::from_utf8_unchecked(o.stdout))
            }
        }, 
        Err(_) => println!("Error running cmd")
    }

    let json_str = r#"
        {
            "name": "Mario",
            "age": 19,
            "is_male": true
        }
    "#;

    read_json_old_way(json_str.to_string());
    read_json_new_way(json_str.to_string());
}


fn read_json_old_way(json_str: String) {
    let res = serde_json::from_str(&json_str);

    if res.is_ok() {
        let p: JsonValue = res.unwrap();
        println!("General name is : {}", p["name"].as_str().unwrap());
    } else {
        println!("Error parsing...");
    }
    
}

fn read_json_new_way(json_str: String) {
    let res = serde_json::from_str(&json_str);

    if res.is_ok() {
        let p: Person = res.unwrap();
        println!("General name is : {}", p.name);
        println!("At age : {}", p.age);
        println!("He is obviously Alpha Male : {}", p.is_male);
    } else {
        println!("Error parsing...");
    }
    
}