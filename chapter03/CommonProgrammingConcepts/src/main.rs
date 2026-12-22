use std::io;
const SECONDS_IN_A_DAY: u32 = 24 * 60 * 60;

fn main() {
    let x = 6;
    let x = x + 1;
    {
        let x = x + 10;
        println!("The value of x: {x}");

    }
    println!("The value of x: {x}");    
    println!("Total seconds in a day: {SECONDS_IN_A_DAY} seconds");

    let float_x = 3.17; // f64 default
    println!("The value of float x is {float_x}");

    let float_y : f32 = 3.17; // explicitly f32
    println!("The value of float y is {float_y}");

    let add_test = 20 + 4;
    let mul_test = 20 * 4;
    let div_test = 20 % 4;
    let rem_test = 20 / 4;
    let trunc_test = 5 / 3;

    println!("Final results : {add_test} {mul_test} {div_test} {rem_test} {trunc_test}");

    let mut bool_x = false;
    println!("Bool X value : {bool_x}");
    bool_x = true;
    println!("Bool X value : {bool_x}");

    let char_x = 'x';
    println!("Char value of x : {char_x}");

    let char_cat = '😻';
    println!("Char cat value : {char_cat}");

    // Compound Types:
    // Tuples:

    let tup_x : (i32, f64, u8) = (22, 3.14, 1);
    println!("The value of tup_x: {tup_x:?}");
    println!("The value of after extraction: {} {} {}", tup_x.0, tup_x.1, tup_x.2);

    let (a,b,c) = tup_x;
    println!("The value of after extraction: {a} {b} {c}");

    // Arrays
    let array_x = [1,2,3,4,5];
    let array_y: [i32;3] = [1,2,3];
    let array_z = [7; 5];

    println!("Array elements are : {} {} {}", array_x[3], array_y[1], array_z[3]);

    let int_array = [1,2,3,4,5];
    let mut index = String::new();

    println!("Please enter index value:");
    io::stdin().read_line(&mut index).expect("Index read failed");

    let index : usize = index.trim().parse().expect("Index entered was not a number");

    println!("Array element at index {index} is {}", int_array[index]);

    // Functions

    another_function();

    function_with_parameters(5);

    calculate_permiter(4,7);

    // statements and expressions
    let value = 
    {
        let x = 10;
        x + 20
    };
    println!("The value assigned is : {value}");

    let number = function_with_return_value(4);
    println!("The value of number is: {number}");

    // Control Flow
    let number = 5;
    if number < 5 {
        println!("Condition is True");
    } else {
        println!("Condition is False");
    }

    // multiple else-if
    let value = 7;
    if value % 4 == 0 {
        println!("Number is divisible by 4");
    } else if value % 3 == 0 {
        println!("Number is divisible by 3");        
    } else if value % 2 == 0{
         println!("Number is divisible by 2");       
    } else {
        println!("Number is not divisible by 2, 3 or 4");
    }

    let condition = true;
    let number_x = if condition {8} else {7};
    println!("The value of number_x is: {number_x}"); 

    // Loops
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2
        }
    };
    println!("The value of result after loop ends: {result}");

    // If you have loops within loops, break and continue apply to the innermost loop at that point. 
    // You can optionally specify a loop label on a loop that you can then use with break or continue 
    // to specify that those keywords apply to the labeled loop instead of the innermost loop. 
    let mut increment = 0;
    'counting_up: loop {
        println!("The value of increment {increment}");
        let mut decrement = 10;
        loop {
            println!("The value of decrement {decrement}");
            if decrement == 9 {
                break;
            }
            if increment == 2{
                break 'counting_up
            }
            decrement -= 1;
        }
        increment += 1;
    }
    println!("The value of increment {increment}");

    let mut count_down = 3;
    while count_down != 0 {
        println!("{count_down}!");
        count_down -= 1;
    }
    println!("LIFT OFF");

    let loop_array = [12,13,14,15,16];

    println!("Printing the array elements");
    for element in loop_array {
        println!("{element}")
    }

    println!("Now printing the elements in reverse");
    for element in loop_array.iter().rev() {
        println!("{element}");
    }

    let test_array = [3, 8, 1, 6, 4];
    let (sum, largest) = summarize(test_array);

    println!("The sum is {sum}, and largest is {largest}");
}

fn another_function()
{
    println!("I am inside another funtions");
}

fn function_with_parameters(x: i32)
{
    println!("The value passed to function is {x}");
}

fn calculate_permiter(length: i32, breadth: i32)
{
    println!("The permiter is {}",2 * (length + breadth));
}

fn function_with_return_value(x : i32) -> i32 
{
    x + 13
}

fn summarize(numbers: [i32; 5]) -> (i32, i32)
{
    let mut sum = 0;
    let mut largest = i32::MIN;
    for element in numbers {
        sum += element;
        if element > largest {
            largest = element;
        }
    }
    (sum, largest)
}