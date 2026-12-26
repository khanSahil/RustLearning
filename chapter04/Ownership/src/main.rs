fn main() {
    let mut s = String::from("Hello");
    s.push_str(", World..!!");
    println!("{s}");

    {
        let name_str = String::from("Sahil Khan");
        println!("[Inside Scope] The name of the person is : {name_str}");
    }
    println!("[Outside Scope] The name of the person is : {s}");

    let x = 5;
    let _y = x;

    let s1 = String::from("Hello");
    println!("{s1}, World...!!");
    let _s2 = s1;
    
    let mut s3 = String::from("Nancy");
    println!("The value of s3 is: {s3}");
    s3 = String::from("Bob");
    println!("The value of s3 is: {s3}");

    let mut s4 = String::from("Harry Potter");
    let s5 = s4.clone();
    println!("s4: {s4}, s5 : {s5}");

    let s_len = calculate_length(&mut s4);
    println!("The length of the string is: {s_len}");    

    let mut mut_string = String::from("America");
    {
        let r1 = &mut mut_string;
        println!("r1: {r1}");
    }
    let r2 = &mut mut_string;

    println!("r2: {r2}");

    // The Slice Type
    let test_string = String::from("Hello World");
    let hello = &test_string[0..5];
    let world = &test_string[6..11];
    println!("{hello} {world}");

    let len = test_string.len();

    let hello = &test_string[..5];
    let world = &test_string[6..len];
    println!("{hello} {world}");

    let hello_world = &test_string[0..len];
    println!("{hello_world}");
    let hello_world = &test_string[..];
    println!("{hello_world}");

    let first_word = first_word(&test_string);
    println!("First word : {first_word}");
}

fn first_word(s : &String) -> &str
{
    for (i, &item) in s.as_bytes().iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    &s[..] 
}

fn calculate_length(s: &mut String) -> usize {
    println!("The string passed: {s}");
    s.push_str(" Movie");
    s.len()
}
