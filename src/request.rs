#[derive(Debug, PartialEq)]
pub enum HttpVersion {
    Http10,
    Http11,
}

#[derive(Debug, PartialEq)]
pub enum Method {
    Get,
    Post,
    Put,
    Delete,
    Patch,
    Head,
    Options,
    Other(String),
}

pub struct Request {
    pub method: Method,
    pub path: String,
    pub http_version: HttpVersion,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}
