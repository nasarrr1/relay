use std::io::{Read, Result};
use std::net::{TcpListener, TcpStream};

// use crate::request;
use crate::parser::parse_request;

// handle client
pub fn handle_client(mut stream: TcpStream) -> Result<()> {
    // buffer to read data from client
    let mut buffer = [0; 1024];
    let mut request_buffer: Vec<u8> = Vec::new();

    // read loop
    loop {
        let bytes_read = stream.read(&mut buffer)?;

        // if disconnected break out the read loop
        if bytes_read == 0 {
            break;
        }

        // handle request
        request_buffer.extend_from_slice(&buffer[..bytes_read]);
        let _ = parse_request(&request_buffer);
    }

    Ok(())
}

pub fn start_server() -> Result<()> {
    // bind the listener to an IP/port and panics if failed
    let listener = TcpListener::bind("127.0.0.1:8080")?;

    // iterate over the incoming streams and checks if the connection isn't faulty,
    // and passes the TcpStream to the handle client function
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let handle = handle_client(stream);
                match handle {
                    Ok(()) => {}
                    Err(e) => {
                        println!("Falied to Handle Client Connection: {}", e)
                    }
                }
            }

            Err(e) => {
                eprintln!("Connection Failed: {}", e);
            }
        }
    }
    Ok(())
}
