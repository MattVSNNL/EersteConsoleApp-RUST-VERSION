use std::io;

pub fn start(){
    println!("What is your name?");

    let name = read_line();

    println!("What is your age?");
    let age: i32 = read_number();

    println!("Hello, {name}. You're {age} years old")
}

fn read_line() -> String {
    let mut input: String = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    return input.trim().to_string();
}

fn read_number() -> i32 {
    loop {
        let input: String = read_line();

        let Ok(number) = input.parse::<i32>() else{
            println!("Not a valid number");
            continue;
        };

        return number;
    }
}