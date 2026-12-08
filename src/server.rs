use crate::parser::parse_request;
use crate::router::route;
use std::io::{Read, Result, Write};
use std::net::{TcpListener, TcpStream};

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
        match parse_request(&request_buffer) {
            Ok(None) => continue,
            Ok(Some(request)) => {
                let response = route(request);
                let serialized_response = response.serialize();
                stream.write_all(&serialized_response)?;
            }
            Err(err) => {
                eprintln!("Failed to parse this request: {:?}", err);
                break;
            }
        }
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
                std::thread::spawn(move || {
                    if let Err(error) = handle_client(stream) {
                        eprintln!("Failed to handle client: {error}");
                    }
                });
            }
            Err(error) => {
                eprintln!("Failed to accept connection: {error}");
            }
        }
    }
    Ok(())
}
