use Vector::vector::Vector;


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init()
    {
        let vec:Vector<i32> = Vector::new();

        assert_eq!(vec.size(), 0);
    }

    #[test]
    fn test_push()
    {
        let mut vec:Vector<i32> = Vector::new();

        vec.push(10);

        assert_ne!(vec.size(), 0);
    }
}

