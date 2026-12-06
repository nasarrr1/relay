use crate::request::{HttpVersion, Method, Request};

#[derive(Debug)]
pub enum ParseError {
    InvalidUtf8(std::str::Utf8Error),
    InvalidContentLength(std::num::ParseIntError),
    MissingMethod,
    MissingRequestTarget,
    MissingHttpVersion,
    UnsupportedHttpVersion(String),
}

// traits
impl From<std::str::Utf8Error> for ParseError {
    fn from(error: std::str::Utf8Error) -> Self {
        ParseError::InvalidUtf8(error)
    }
}

// traits
impl From<std::num::ParseIntError> for ParseError {
    fn from(error: std::num::ParseIntError) -> Self {
        ParseError::InvalidContentLength(error)
    }
}

pub fn parse_request(request_buffer: &[u8]) -> Result<Option<Request>, ParseError> {
    let request_separator = b"\r\n\r\n";
    let request_line_separator = b"\r\n";

    let separator_position = request_buffer
        .windows(request_separator.len())
        .position(|window| window == request_separator);

    // If the header terminator hasn't arrived yet, the request is incomplete.
    // Return immediately instead of nesting everything inside another if let.
    let Some(separator_position) = separator_position else {
        return Ok(None);
    };

    let headers = &request_buffer[..separator_position];
    let body = &request_buffer[separator_position + request_separator.len()..];

    let request_line_position = headers
        .windows(request_line_separator.len())
        .position(|window| window == request_line_separator);

    // Same principle: if we haven't received the request-line separator,
    // we need more data.
    let Some(request_line_position) = request_line_position else {
        return Ok(None);
    };

    let request_line = &headers[..request_line_position];
    let remaining_headers = &headers[request_line_position + request_line_separator.len()..];

    let request_line_str = std::str::from_utf8(request_line)?;

    let mut request_line_parts = request_line_str.split_whitespace();

    let methods = request_line_parts.next().ok_or(ParseError::MissingMethod)?;
    let request_target = request_line_parts
        .next()
        .ok_or(ParseError::MissingRequestTarget)?;
    let http_version = request_line_parts
        .next()
        .ok_or(ParseError::MissingHttpVersion)?;

    let parsed_methods = match methods {
        "GET" => Method::Get,
        "POST" => Method::Post,
        "PUT" => Method::Put,
        "DELETE" => Method::Delete,
        "PATCH" => Method::Patch,
        "HEAD" => Method::Head,
        "OPTIONS" => Method::Options,
        other => Method::Other(other.to_string()),
    };

    let parsed_http_version = match http_version {
        "HTTP/1.0" => HttpVersion::Http10,
        "HTTP/1.1" => HttpVersion::Http11,
        other => return Err(ParseError::UnsupportedHttpVersion(other.to_string())),
    };

    let remaining_headers_str = std::str::from_utf8(remaining_headers)?;

    let mut parsed_headers: Vec<(String, String)> = Vec::new();
    let header_lines = remaining_headers_str.lines();

    for line in header_lines {
        if let Some((name, value)) = line.split_once(':') {
            parsed_headers.push((name.to_string(), value.trim().to_string()));
        }
    }

    let content_length_header = parsed_headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case("Content-Length"));

    let content_length = content_length_header.map(|(_, value)| value.parse::<usize>());

    // This match is now the final expression of the function.
    // Every branch returns Result<bool, ParseError>.
    match content_length {
        Some(Ok(length)) => {
            if body.len() < length {
                return Ok(None);
            }
        }

        Some(Err(error)) => {
            return Err(ParseError::InvalidContentLength(error));
        }

        None => {}
    }

    let request_struct = Request {
        method: parsed_methods,
        path: request_target.to_string(),
        http_version: parsed_http_version,
        headers: parsed_headers,
        body: body.to_vec(),
    };

    Ok(Some(request_struct))
}

// unit tests
#[cfg(test)]
mod tests {
    use super::*;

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
}
