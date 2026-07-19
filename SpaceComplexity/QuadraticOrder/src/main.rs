#[allow(dead_code)]
fn quadratic(n: i32) {
    let matrix = vec![vec![0; n as usize]; n as usize];
    let mut list = Vec::new();
    for i in 0..n {
        let mut tmp = Vec::new();
        for j in 0..n {
            tmp.push(0);
        }
        list.push(tmp)
    }

}
fn main() {

    quadratic(10);
}
