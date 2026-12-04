use crate::server::start_server;
use std::io::Result;

pub mod parser;
pub mod request;
pub mod server;

// Entry point
fn main() -> Result<()> {
    start_server()
}
