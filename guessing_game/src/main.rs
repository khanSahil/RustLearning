
use std::io;

fn main()
{
    println!("Guessing Game Begins");
    println!("Please enter a number:");

    let mut guess = String::new();
    io::stdin().read_line(&mut guess).expect("Readline Failed");

    println!("You entered : {guess}");
}