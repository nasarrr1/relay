use relay::response::Response;

#[test]
fn test_serialize_basic_response() {
    let response = Response {
        status_code: 200,
        content_length: None,
        headers: vec![("Content-Type".to_string(), "text/plain".to_string())],
        body: b"Hello, Relay!".to_vec(),
    };

    let serialized = response.serialize();

    let expected = b"HTTP/1.1 200 OK\r\n\
Content-Type: text/plain\r\n\
Content-Length: 13\r\n\
\r\n\
Hello, Relay!";

    assert_eq!(serialized, expected);
}

#[test]
fn test_serialize_empty_body() {
    let response = Response {
        status_code: 200,
        content_length: None,
        headers: vec![],
        body: vec![],
    };

    let serialized = response.serialize();

    let expected = b"HTTP/1.1 200 OK\r\n\
Content-Length: 0\r\n\
\r\n";

    assert_eq!(serialized, expected);
}

#[test]
fn test_serialize_binary_body() {
    let response = Response {
        status_code: 200,
        headers: vec![],
        content_length: None,
        body: vec![0, 255, 128, 42],
    };

    let serialized = response.serialize();

    let header = b"HTTP/1.1 200 OK\r\n\
Content-Length: 4\r\n\
\r\n";

    let mut expected = header.to_vec();
    expected.extend_from_slice(&[0, 255, 128, 42]);

    assert_eq!(serialized, expected);
}

#[test]
fn test_serializer_ignores_user_content_length() {
    let response = Response {
        status_code: 200,
        content_length: None,
        headers: vec![
            ("Content-Length".to_string(), "999".to_string()),
            ("Content-Type".to_string(), "text/plain".to_string()),
        ],
        body: b"Hello".to_vec(),
    };

    let serialized = response.serialize();

    let expected = b"HTTP/1.1 200 OK\r\n\
Content-Type: text/plain\r\n\
Content-Length: 5\r\n\
\r\n\
Hello";

    assert_eq!(serialized, expected);
}

#[test]
fn test_head_response_preserves_content_length_without_body() {
    let response = Response {
        status_code: 200,
        headers: vec![],
        body: vec![],
        content_length: Some(16),
    };

    let serialized = String::from_utf8(response.serialize()).unwrap();

    assert!(serialized.contains("Content-Length: 16\r\n"));
    assert!(serialized.ends_with("\r\n\r\n"));
}
