# Relay

A lightweight HTTP/1.1 server built from scratch in Rust, using only the standard library.

Relay is a learning project focused on understanding HTTP fundamentals, TCP networking, request parsing, response serialization, and concurrent connection handling.

## Features

- HTTP/1.1 request parsing
- HTTP response serialization
- GET, HEAD, and POST handling
- Basic status codes and error responses
- Request body parsing with `Content-Length`
- Static HTML and CSS file serving
- Basic path traversal protection
- Thread-per-connection concurrency

## Getting Started

**Requirements:** Rust and Cargo.

Clone the repository:

```bash
git clone <https://github.com/nasarrr1/relay.git>
cd relay
```

Run the server:

```bash
cargo run
```

The server listens on:

```text
http://127.0.0.1:8080
```

## Project Structure

```text
relay/
├── public/
│   ├── index.html
│   └── style.css
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── parser.rs
│   ├── request.rs
│   ├── response.rs
│   ├── router.rs
│   ├── server.rs
│   └── static_files.rs
└── tests/
```

## Testing

Run the test suite:

```bash
cargo test
```

## Scope and Limitations

Relay is an educational HTTP server, not a production-ready web server.

It currently does not support:

- HTTPS / TLS
- HTTP/2 or HTTP/3
- Chunked transfer encoding
- Persistent connections
- Async I/O or thread pools

## Built With

- Rust
- `std::net`
- `std::fs`
- `std::thread`

---

**Built to learn Rust and understand how HTTP servers work under the hood.**
