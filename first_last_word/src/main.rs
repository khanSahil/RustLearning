//use::std::io;

fn main() {
    let input_str = String::from("Hello World");

    println!("First Word: {}", first_word(&input_str));
    println!("Last Word: {}", last_word(&input_str));
}

fn first_word(str: &str) -> &str
{
    for (i, &item) in str.as_bytes().iter().enumerate() {
        if item == b' '{
            return &str[0..i];
        }
    }
    &str[..]
} 

fn last_word(input_str: &str) -> &str
{
    for (i, &item) in input_str.as_bytes().iter().enumerate().rev() {
        if item == b' '{
            return &input_str[i+1..];
        }
    }
    input_str
} 