mod vector;
use vector::Vector;

#[allow(unused_variables)]
fn main() {

    println!("Hello, world!");

    let mut vec: Vector<i32> = Vector::new();

    for i in 0..5 {
        vec.push(i);
    }

    println!("Size: {}", vec.size());
    println!("Capacity: {}", vec.capacity());

    let top = vec.pop().unwrap();
    println!("Top: {}", top);


}
