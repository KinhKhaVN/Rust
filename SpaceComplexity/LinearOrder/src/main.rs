use std::collections::HashMap;
#[allow(dead_code)]
struct Node<T>{
    value: T,
    left: Option<Box<Node<T>>>,
    right: Option<Box<Node<T>>>,
}


#[allow(unused)]
fn linear(n: i32) {
    let mut nums = vec![0; n as usize];
    let mut nodes = Vec::<i32>::new();
    let mut map = HashMap::<i32, String>::new();

    for i in 0..=n {
        map.insert(i, (i*i).to_string());
    }

}

#[allow(unused_variables)]

fn main() {

    linear(10);
}
