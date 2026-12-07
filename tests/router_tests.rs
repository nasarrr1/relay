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

#[test]
fn test_get_root_returns_200() {
    let request = create_request(Method::Get, "/");

    let response = route(request);

    assert_eq!(response.status_code, 200);
    assert_eq!(response.body, b"Hello from relay");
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
