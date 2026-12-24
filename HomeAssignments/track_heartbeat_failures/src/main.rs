fn main() {

    let heartbeat_patter: [bool;10] = [false; 10];
    let (total_failure, longest_failure_streak) = heartbeat_failure_tracker(heartbeat_patter);
    println!("TF {total_failure}, and LFS : {longest_failure_streak}");
}

fn heartbeat_failure_tracker(pattern : [bool;10]) -> (i32, i32)
{
    println!("Inside the tracker");
    let mut false_count = 0;
    let mut total_failure = 0;
    let mut longest_failure_streak = 0;
    let mut attempt = 0;

    for item in pattern {
        attempt += 1;
        if item == false {
            false_count += 1;
            total_failure += 1;
            if false_count % 3 == 0 {
                println!("Attempt {attempt}: {false_count} consecutive failures");
            }
            if false_count > longest_failure_streak {
                longest_failure_streak = false_count;
            }
        } else {
            false_count = 0;
        }
    }
    (total_failure, longest_failure_streak)
}