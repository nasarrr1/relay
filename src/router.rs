use crate::{
    request::{Method, Request},
    response::Response,
};

pub fn route(request: Request) -> Response {
    match request.path.as_str() {
        "/" => match request.method {
            Method::Get => Response {
                status_code: 200,
                headers: vec![],
                content_length: None,
                body: b"Hello from relay".to_vec(),
            },
            Method::Head => Response {
                status_code: 200,
                headers: vec![],
                content_length: Some(b"Hello from relay".len()),
                body: vec![],
            },
            _ => Response {
                status_code: 405,
                headers: vec![("Allow".to_string(), "GET, HEAD".to_string())],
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
