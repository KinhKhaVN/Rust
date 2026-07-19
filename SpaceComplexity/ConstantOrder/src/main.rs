use std::rc::Rc;
use std::cell::RefCell;

#[allow(unused)]
struct Node {
    val: i32,
    next: Option<Rc<RefCell<Node>>>,
}

impl Node {
    fn new(val: i32) -> Self{
        Self {val: val, next: None}
    }
}


fn main() {
    println!("Hello, world!");

    let node: Node = Node::new(10); 
    println!("{}", node.val);
}
