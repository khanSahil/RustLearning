fn main() {
    let host = String::from("node-01");
    let borrowed = &host; // borrow instead of move, so host is still valid in println!
    println!("{host} {borrowed}");

    let mut status = String::from("ready");
    status.push_str("-prod");
    let r1 = &status; // push_str's mutable borrow ends before r1's shared borrow begins, so they don't overalap
    println!("{r1}");

    let label = make_label();
    println!("{label}");
}

fn make_label() -> String { // return the owned String; &s would point to s after it is dropped
    let s = String::from("hpa");
    s
}