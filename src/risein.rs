pub mod riseIn {
    pub fn greet (name: Option<&str>) {
        match name {
            Some(n) => println!("{} said Hello", n),
            None => println!("Hello from Rust"),
        }
    } 

    fn divide (x: i32, y: i32) -> Result<i32, String> {
        if y == 0 {
            Err("Can not divide on 0".to_string())
        } else {
            Ok(x/y)
        }
    }

    pub fn divide_result() {
        let a: i32 = 10;
        let b: i32 = 2;
        let res = divide(a, b);

        match res {
            Ok(r) => println!("divide {} by {} is : {}", a, b, r),
            Err(err) => println!("error : {}", err)
        }
    }

    pub mod calculator {
        pub enum Operation {
            Add(f32, f32),
            Subtract(f32,f32),
            Divide(f32, f32),
            Multiply(f32, f32),
            Modulo(f32, f32),
        }

        pub fn calculate (op: &Operation) -> Result<f32, String> {
            match op {
                Operation::Add(a, b) => Ok(a + b),
                Operation::Subtract(a, b) => Ok(a - b),
                Operation::Multiply(a, b) => Ok(a * b),
                Operation::Modulo(a, b) => Ok(a % b),
                Operation::Divide(a, b) => {
                    if (*b == 0.0) {
                        Err("Can not divide on 0".to_string())
                    } else {
                        Ok(a / b)
                    }
                },
            }
        }

        pub fn get_input_number1() -> f32 {
            let mut input = String::new();
            
            std::io::stdin().read_line(&mut input);
            let num: f32 = input.trim().parse().expect("failed to parse");
            return num;
        }

        pub fn get_input_number2() -> f32 {
            let mut input = String::new();
            
            std::io::stdin().read_line(&mut input);
            let num: f32 = input.trim().parse().expect("failed to parse");
            return num;
        }

        pub fn main_job () {
            let n1 = get_input_number1();
            let n2 = get_input_number2();

            match calculate(&Operation::Add(n1, n2)) {
                Ok(n) => println!("{} + {} = {}", n1, n2, n),
                Err(_) => println!("error happens during application")
            }

            match calculate(&Operation::Subtract(n1, n2)) {
                Ok(n) => println!("{} - {} = {}", n1, n2, n),
                Err(_) => println!("error happens during application")
            }

            match calculate(&Operation::Multiply(n1, n2)) {
                Ok(n) => println!("{} * {} = {}", n1, n2, n),
                Err(_) => println!("error happens during application")
            }

            match calculate(&Operation::Modulo(n1, n2)) {
                Ok(n) => println!("{} % {} = {}", n1, n2, n),
                Err(_) => println!("error happens during application")
            }

            match calculate(&Operation::Divide(n1, n2)) {
                Ok(n) => println!("{} / {} = {}", n1, n2, n),
                Err(_) => println!("error happens during application")
            }
        }
    }

    pub mod traits {

        pub fn traits() {
            pub fn affect<T>(value: T) -> T {
                value
            }

            let x = affect(42); // works with integers
            let y = affect("hello"); // works with strings

            trait Speak {
                fn speak(&self);
            }


            struct Dog {
                name: String,
            }
            
            struct Cat {
                name: String,
            }

            struct Panda {
                name: String,
            }

            impl Speak for Dog {
                fn speak(&self) {
                    println!("{} says: Woof!", self.name);
                }
            }

            impl Speak for Cat {
                fn speak(&self) {
                    println!("{} says: Meow!", self.name);
                }
            }

            impl Speak for Panda {
                fn speak(&self) {
                    println!("{} says: Grr!", self.name);
                }
            }

            trait Display {
                fn display(&self) -> String;
            }

            struct Circle {
                radius: f64,
            }

            struct Rectangle {
                width: f64,
                height: f64,
            }

            impl Display for Circle {
                fn display(&self) -> String {
                    format!("Circle with radius: {}", self.radius)
                }
            }

            impl Display for Rectangle {
                fn display(&self) -> String {
                    format!("Rectangle with width: {} and height: {}", self.width, self.height)
                }
            }

            let b = Box::new(10);

            println!("b = {}", *b);

            enum List {
                Cons(i32, Box<List>),
                Nil,
            }
            
            use List::{Cons, Nil};

            pub fn create_list() -> List {
                let list = Cons(1,
                    Box::new(Cons(2,
                        Box::new(Cons(3,
                            Box::new(Nil))))));

                list
            }

        }




        trait Drawable {
            fn draw(&self);
        }

        struct Circle {
            radius: f64,
        }

        struct Rectangle {
            width: f64,
            height: f64,
        }

        impl Drawable for Circle {
            fn draw(&self) {
                println!("Drawing a circle with radius {}", self.radius);
            }
        }

        impl Drawable for Rectangle {
            fn draw(&self) {
                println!("Drawing a rectangle with width {} and height {}", self.width, self.height);
            }
        }


        fn draw_object(d: &dyn Drawable) {
            d.draw();
        }

        fn main_draw() {
            let circle = Circle { radius: 5.0 };
            let rectangle = Rectangle { width: 4.0, height: 3.0 };

            draw_object(&circle); // Output: Drawing a circle with radius 5
            draw_object(&rectangle); // Output: Drawing a rectangle with width 4 and height 3
        }

    }
}