#[allow(dead_code)]
fn linear_recur(n: i32) {
    println!("Recursive n = {}", n);
    if n == 1 {
        return;
    };
    linear_recur(n -1);
}


fn main() {

    linear_recur(10);
}
