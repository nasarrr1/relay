use relay::{
    request::{HttpVersion, Method, Request},
    router::route,
};

fn create_request(method: Method, path: &str) -> Request {
    Request {
        method,
        path: path.to_string(),
        http_version: HttpVersion::Http11,
        headers: vec![],
        body: vec![],
    }
}

fn create_request_with_body(method: Method, path: &str, body: &[u8]) -> Request {
    Request {
        method,
        path: path.to_string(),
        http_version: HttpVersion::Http11,
        headers: vec![],
        body: body.to_vec(),
    }
}

#[test]
fn test_get_root_returns_200() {
    let request = create_request(Method::Get, "/");

    let response = route(request);

    assert_eq!(response.status_code, 200);
    let expected = std::fs::read("public/index.html").unwrap();
    assert_eq!(response.body, expected);
}

#[test]
fn test_head_root_returns_200_with_empty_body() {
    let request = create_request(Method::Head, "/");

    let response = route(request);

    assert_eq!(response.status_code, 200);
    assert!(response.body.is_empty());
}

#[test]
fn test_post_root_returns_405() {
    let request = create_request(Method::Post, "/");

    let response = route(request);

    assert_eq!(response.status_code, 405);
    assert_eq!(response.body, b"Method Not Allowed");
}

#[test]
fn test_unsupported_methods_return_405() {
    let methods = [Method::Put, Method::Delete, Method::Patch, Method::Options];

    for method in methods {
        let request = create_request(method, "/");
        let response = route(request);

        assert_eq!(response.status_code, 405);
        assert_eq!(response.body, b"Method Not Allowed");
    }
}

#[test]
fn test_405_response_contains_allow_header() {
    let request = create_request(Method::Post, "/");

    let response = route(request);

    let allow_header = response
        .headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case("allow"));

    assert_eq!(
        allow_header,
        Some(&("Allow".to_string(), "GET, HEAD".to_string()))
    );
}

#[test]
fn test_unknown_path_returns_404() {
    let request = create_request(Method::Get, "/unknown");

    let response = route(request);

    assert_eq!(response.status_code, 404);
    assert_eq!(response.body, b"Not Found");
}

#[test]
fn test_post_unknown_path_returns_404() {
    let request = create_request(Method::Post, "/unknown");

    let response = route(request);

    assert_eq!(response.status_code, 404);
    assert_eq!(response.body, b"Not Found");
}

#[test]
fn test_unknown_method_on_unknown_path_returns_404() {
    let request = create_request(Method::Other("CUSTOM".to_string()), "/unknown");

    let response = route(request);

    assert_eq!(response.status_code, 404);
}

#[test]
fn test_post_submit_returns_201_with_body() {
    let request = create_request_with_body(Method::Post, "/submit", b"Hello Relay");
    let response = route(request);

    assert_eq!(response.status_code, 201);
    assert_eq!(response.body, b"Created");
}

#[test]
fn test_post_submit_returns_400_with_empty_body() {
    let request = create_request_with_body(Method::Post, "/submit", b"");
    let response = route(request);

    assert_eq!(response.status_code, 400);
    assert_eq!(response.body, b"Bad Request");
}

#[test]
fn test_get_submit_returns_405() {
    let request = create_request_with_body(Method::Get, "/submit", b"");
    let response = route(request);

    assert_eq!(response.status_code, 405);
    assert_eq!(response.body, b"Method Not Allowed");

    assert!(
        response
            .headers
            .iter()
            .any(|(key, value)| { key.eq_ignore_ascii_case("allow") && value == "POST" })
    );
}
