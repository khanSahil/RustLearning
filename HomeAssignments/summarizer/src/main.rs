fn main() {
    let input_array = [3, 8, 1, 6, 4];
    let (sum, max) = summarize(&input_array[3..]);
    println!("Max value: {max}, Sum Value: {sum}");
}

fn summarize(input_array: &[i32]) -> (i32, i32)
{
    let (mut max_value, mut sum_value) = (i32::MIN,0);
    for &item in input_array
    {
        sum_value += item;
        if item > max_value {
            max_value = item;
        }
    }
    (sum_value,max_value)
}