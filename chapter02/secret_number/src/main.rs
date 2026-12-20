use std::io;
use std::cmp::*;
use rand::*;

fn main() {
    println!("Guessing game begins");

    let secret_number = rand::rng().random_range(1..=10);
    
    let x = loop {
        println!("Please enter a valid number");
        
        let mut guess = String::new();
        io::stdin().read_line(&mut guess).expect("Read Line Failed");

        let guess: u32 = match guess.trim().parse()
        {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You entered {guess}");
        //println!("Number selected : {secret_number}");

        match guess.cmp(& secret_number)
        {
            Ordering::Less => println!("You selected lower number"),
            Ordering::Greater => println!("You selected higher number"),
            Ordering::Equal => 
            {
                println!("You selected right number, you won..!!");
                break guess
            }
        }
    };
     println!("The value of x is {x}");     // shorter: variable name inside the braces
}