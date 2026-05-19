use std::io::{BufRead, Write};

fn main() {
    let listener = std::net::TcpListener::bind("localhost:8080").unwrap();
    
    for mut stream in listener.incoming().flatten() {
        let mut reader = std::io::BufReader::new(&mut stream);
        loop {
            let mut line = String::new();
            reader.read_line(&mut line);
            if line.trim().is_empty() {
                break;
            }
            print!("{line}");
        }
        stream.write_all(b"HTTP/1.1 200 OK\r\n\r\nHello!").unwrap();
    }
}
