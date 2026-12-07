use crate::{request::Request, response::Response};

pub fn route(request: Request) -> Response {
    match request.path.as_str() {
        "/" => Response {
            status_code: 200,
            headers: vec![],
            body: b"Hello from relay".to_vec(),
        },
        _ => Response {
            status_code: 404,
            headers: vec![],
            body: b"Not Found".to_vec(),
        },
    }
}
