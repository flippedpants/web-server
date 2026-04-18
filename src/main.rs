use std::net::{TcpListener, TcpStream};
use std::io::prelude::*;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8000").unwrap();

    for stream in listener.incoming(){
        let stream = stream.unwrap();

        handle_connection(stream);
    }
}

fn handle_connection(mut stream: TcpStream) {
    let mut buffer = [0; 1024];
    let bytes_read = stream.read(&mut buffer).unwrap();

    println!("{}",String::from_utf8_lossy(&buffer));

    let request = String::from_utf8_lossy(&buffer[..bytes_read]);

    let response = if request.starts_with("GET / "){
        "HTTP/1.1 200 OK\r\n\r\n <h1>HELLO</h1>"
    } else if request.starts_with("GET /login "){
        "HTTP/1.1 200 OK\r\n\r\n<h1>Login Page</h1>"
    }
    else {
        "HTTP/1.1 404 NOT FOUND\r\n\r\n <h1>404 - Not Found </h1>"
    };

    stream.write(response.as_bytes()).unwrap();
    stream.flush().unwrap();
}
