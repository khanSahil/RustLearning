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
}

fn calculate_length(s: &mut String) -> usize {
    println!("The string passed: {s}");
    s.push_str(" Movie");
    s.len()
}
