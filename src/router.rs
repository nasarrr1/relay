use crate::{
    request::{Method, Request},
    response::Response,
    static_file::serve_file,
};

pub fn route(request: Request) -> Response {
    match request.path.as_str() {
        "/" | "/style.css" => match request.method {
            Method::Get => serve_static_file(&request.path, false),
            Method::Head => serve_static_file(&request.path, true),
            _ => Response {
                status_code: 405,
                headers: vec![("Allow".to_string(), "GET, HEAD".to_string())],
                content_length: None,
                body: b"Method Not Allowed".to_vec(),
            },
        },

        "/submit" => match request.method {
            Method::Post => {
                if request.body.is_empty() {
                    Response {
                        status_code: 400,
                        headers: vec![],
                        content_length: None,
                        body: b"Bad Request".to_vec(),
                    }
                } else {
                    Response {
                        status_code: 201,
                        headers: vec![],
                        content_length: None,
                        body: b"Created".to_vec(),
                    }
                }
            }
            _ => Response {
                status_code: 405,
                headers: vec![("Allow".to_string(), "POST".to_string())],
                content_length: None,
                body: b"Method Not Allowed".to_vec(),
            },
        },

        _ => Response {
            status_code: 404,
            headers: vec![],
            content_length: None,
            body: b"Not Found".to_vec(),
        },
    }
}

fn serve_static_file(path: &str, head_only: bool) -> Response {
    match serve_file(path) {
        Ok(contents) => {
            let content_length = contents.len();

            let content_type = if path.ends_with(".css") {
                "text/css"
            } else {
                "text/html"
            };

            Response {
                status_code: 200,
                headers: vec![(
                    "Content-Type".to_string(),
                    format!("{content_type}; charset=utf-8"),
                )],
                content_length: if head_only {
                    Some(content_length)
                } else {
                    None
                },
                body: if head_only { vec![] } else { contents },
            }
        }

        Err(error) => {
            let (status_code, body) = match error.kind() {
                std::io::ErrorKind::NotFound => (404, b"Not Found".to_vec()),
                std::io::ErrorKind::InvalidInput => (400, b"Bad Request".to_vec()),
                _ => (500, b"Internal Server Error".to_vec()),
            };

            Response {
                status_code,
                headers: vec![],
                content_length: None,
                body,
            }
        }
    }
}
