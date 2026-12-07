use relay::parser::{ParseError, parse_request};
use relay::request::{HttpVersion, Method};

#[test]
fn test_valid_get_request() {
    let request = b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n";
    let parsed_test = parse_request(request);
    assert!(matches!(&parsed_test, Ok(Some(_))));

    let parsed_request = parsed_test.unwrap().unwrap();
    assert_eq!(parsed_request.method, Method::Get);
    assert_eq!(parsed_request.path, "/");
    assert_eq!(parsed_request.http_version, HttpVersion::Http11);
}

#[test]
fn test_incomplete_request() {
    let request = b"GET / HTTP/1.1\r\nHost: localhost\r\n";
    let parsed_test = parse_request(request);
    assert!(matches!(parsed_test, Ok(None)));
}

#[test]
fn test_unsupported_http_version() {
    let request = b"GET / HTTP/2.0\r\nHost: localhost\r\n\r\n";
    let parsed_test = parse_request(request);

    assert!(matches!(
        parsed_test,
        Err(ParseError::UnsupportedHttpVersion(_))
    ))
}

#[test]
fn test_invalid_content_length() {
    let request = b"POST / HTTP/1.1\r\nHost: localhost\r\nContent-Length: abc\r\n\r\n";
    let parsed_test = parse_request(request);

    assert!(matches!(
        parsed_test,
        Err(ParseError::InvalidContentLength(_))
    ))
}

#[test]
fn test_incomplete_body() {
    let request = b"POST / HTTP/1.1\r\nHost: localhost\r\nContent-Length: 5\r\n\r\nHi";
    let parsed_test = parse_request(request);

    assert!(matches!(parsed_test, Ok(None)))
}

#[test]
fn test_valid_post_request() {
    let request = b"POST / HTTP/1.1\r\nHost: localhost\r\nContent-Length: 5\r\n\r\nHello";
    let parsed_test = parse_request(request);
    assert!(matches!(&parsed_test, Ok(Some(_))));

    let parsed_request = parsed_test.unwrap().unwrap();
    assert_eq!(parsed_request.body, b"Hello")
}

#[test]
fn test_post_without_body() {
    let request = b"POST / HTTP/1.1\r\nHost: localhost\r\nContent-Length: 0\r\n\r\n";
    let parsed_test = parse_request(request);
    assert!(matches!(parsed_test, Ok(Some(_))));

    let parsed_request = parsed_test.unwrap().unwrap();
    assert_eq!(parsed_request.body, b"")
}

#[test]
fn test_unexpected_extra_component() {
    let request = b"GET / HTTP/1.1 EXTRA\r\nHost: localhost\r\n\r\n";
    let parsed_test = parse_request(request);

    assert!(matches!(
        parsed_test,
        Err(ParseError::UnexpectedRequestLineComponent(_))
    ))
}

#[test]
fn test_empty_method() {
    let request = b" GET / HTTP/1.1\r\nHost: localhost\r\n\r\n";
    let parsed_test = parse_request(request);

    assert!(matches!(
        parsed_test,
        Err(ParseError::EmptyRequestLineComponent)
    ))
}

#[test]
fn test_empty_request_target() {
    let request = b"GET  HTTP/1.1\r\nHost: localhost\r\n\r\n";
    let parsed_test = parse_request(request);

    assert!(matches!(
        parsed_test,
        Err(ParseError::EmptyRequestLineComponent)
    ))
}

#[test]
fn test_empty_http_version() {
    let request = b"GET / \r\nHost: localhost\r\n\r\n";
    let parsed_test = parse_request(request);

    assert!(matches!(
        parsed_test,
        Err(ParseError::EmptyRequestLineComponent)
    ))
}

#[test]
fn test_header_without_colon() {
    let request = b"GET / HTTP/1.1\r\nHost: localhost\r\nInvalidHeader\r\n\r\n";
    let parsed_test = parse_request(request);

    assert!(matches!(parsed_test, Err(ParseError::MalformedHeader)))
}

#[test]
fn test_empty_header_name() {
    let request = b"GET / HTTP/1.1\r\n: value\r\n\r\n";
    let parsed_test = parse_request(request);

    assert!(matches!(parsed_test, Err(ParseError::MalformedHeader)))
}

#[test]
fn test_white_spaces_in_headers() {
    let request = b"GET / HTTP/1.1\r\nHost : localhost\r\n\r\n";
    let parsed_test = parse_request(request);

    assert!(matches!(parsed_test, Err(ParseError::MalformedHeader)))
}

#[test]
fn test_identical_duplicates_values() {
    let request = b"POST / HTTP/1.1\r\nHost: localhost\r\nContent-Length: 5\r\nContent-Length: 5\r\n\r\nHello";
    let parsed_test = parse_request(request);

    assert!(matches!(
        parsed_test,
        Err(ParseError::DuplicateContentLength)
    ))
}

#[test]
fn test_conflicting_duplicate_values() {
    let request = b"POST / HTTP/1.1\r\nHost: localhost\r\nContent-Length: 5\r\nContent-Length: 10\r\n\r\nHello";
    let parsed_test = parse_request(request);

    assert!(matches!(
        parsed_test,
        Err(ParseError::DuplicateContentLength)
    ))
}

#[test]
fn test_missing_host() {
    let request = b"GET / HTTP/1.1\r\nUser-Agent: Relay\r\n\r\n";
    let parsed_test = parse_request(request);

    assert!(matches!(parsed_test, Err(ParseError::MissingHost)));
}

#[test]
fn test_duplicate_host() {
    let request = b"GET / HTTP/1.1\r\nHost: localhost\r\nHost: example.com\r\n\r\n";
    let parsed_test = parse_request(request);

    assert!(matches!(parsed_test, Err(ParseError::DuplicateHost)));
}

#[test]
fn test_empty_host() {
    let request = b"GET / HTTP/1.1\r\nHost: \r\n\r\n";
    let parsed_test = parse_request(request);

    assert!(matches!(parsed_test, Err(ParseError::EmptyHost)));
}

#[test]
fn test_http10_without_host() {
    let request = b"GET / HTTP/1.0\r\nUser-Agent: Relay\r\n\r\n";
    let parsed_test = parse_request(request);

    assert!(matches!(parsed_test, Ok(Some(_))));
}

#[test]
fn test_invalid_header_name_character() {
    let request = b"GET / HTTP/1.1\r\nHost: localhost\r\nBad@Header: value\r\n\r\n";
    let parsed_test = parse_request(request);

    assert!(matches!(parsed_test, Err(ParseError::MalformedHeader)));
}

#[test]
fn test_valid_header_name_special_characters() {
    let request = b"GET / HTTP/1.1\r\nHost: localhost\r\nX-Test_1: value\r\n\r\n";
    let parsed_test = parse_request(request);

    assert!(matches!(parsed_test, Ok(Some(_))));
}

#[test]
fn test_body_does_not_exceed_content_length() {
    let request = b"POST / HTTP/1.1\r\nHost: localhost\r\nContent-Length: 5\r\n\r\nHelloEXTRA";

    let parsed = parse_request(request).unwrap().unwrap();

    assert_eq!(parsed.body, b"Hello");
}

#[test]
fn test_request_without_content_length_has_empty_body() {
    let request = b"POST / HTTP/1.1\r\nHost: localhost\r\n\r\nEXTRA_DATA";

    let parsed = parse_request(request).unwrap().unwrap();

    assert!(parsed.body.is_empty());
}

#[test]
fn test_zero_content_length() {
    let request = b"POST / HTTP/1.1\r\nHost: localhost\r\nContent-Length: 0\r\n\r\n";

    let parsed = parse_request(request).unwrap().unwrap();

    assert!(parsed.body.is_empty());
}

#[test]
fn test_reject_content_length_with_transfer_encoding() {
    let request = b"POST / HTTP/1.1\r\nHost: localhost\r\nContent-Length: 5\r\nTransfer-Encoding: chunked\r\n\r\nHello";

    let result = parse_request(request);

    assert!(matches!(
        result,
        Err(ParseError::TransferEncodingUnsupported)
    ));
}

#[test]
fn test_transfer_encoding_without_content_length() {
    let request = b"POST / HTTP/1.1\r\nHost: localhost\r\nTransfer-Encoding: chunked\r\n\r\n";

    let result = parse_request(request);

    assert!(matches!(
        result,
        Err(ParseError::TransferEncodingUnsupported)
    ));
}
