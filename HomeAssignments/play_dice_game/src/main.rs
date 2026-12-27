use::std::io;

fn main() {
println!("
================
Dice Game Begins
================
");
    let score = play_dice_game();
    println!("Score: {score}");
}

 fn play_dice_game() -> u32 {
     let dice_rolls = [2, 6, 1];
     let mut score: u32 = 0;
     let mut count = 0;
 
     let final_score = loop {
         let mut choice = String::new();
         println!("Please enter your number 1: Low, 2: High");
         io::stdin().read_line(&mut choice).expect("Reading number failed");
 
         let choice: u32 = match choice.trim().parse() {
             Ok(num) => num,
             Err(_) => {
                 println!("Please enter a valid number");
                 continue;
             }
         };
 
         match choice {
             1..=2 => {
                 let roll = dice_rolls[count];
                 let roll_type = if roll <= 3 { 1 } else { 2 };
 
                 if choice == roll_type {
                     score += 1;
                     println!("Rolled {roll}. Correct!");
                 } else {
                     println!("Rolled {roll}. Wrong.");
                 }
 
                 count += 1;
                 if count == 3 {
                     break score;
                 }
             }
             _ => {
                 println!("Number is not 1 or 2");
                 continue;
             }
         }
     };
 
     final_score
 }