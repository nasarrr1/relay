use crate::request::{HttpVersion, Method, Request};

#[derive(Debug)]
pub enum ParseError {
    InvalidUtf8(std::str::Utf8Error),
    InvalidContentLength(std::num::ParseIntError),
    MissingMethod,
    MissingRequestTarget,
    MissingHttpVersion,
    UnsupportedHttpVersion(String),
    UnexpectedRequestLineComponent(String),
    EmptyRequestLineComponent,
    MalformedHeader,
    DuplicateContentLength,
    DuplicateHost,
    MissingHost,
    EmptyHost,
    TransferEncodingUnsupported,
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

    let mut request_line_parts = request_line_str.split(' ');

    let methods = request_line_parts.next().ok_or(ParseError::MissingMethod)?;

    if methods.is_empty() {
        return Err(ParseError::EmptyRequestLineComponent);
    }

    let request_target = request_line_parts
        .next()
        .ok_or(ParseError::MissingRequestTarget)?;

    if request_target.is_empty() {
        return Err(ParseError::EmptyRequestLineComponent);
    }

    let http_version = request_line_parts
        .next()
        .ok_or(ParseError::MissingHttpVersion)?;

    if http_version.is_empty() {
        return Err(ParseError::EmptyRequestLineComponent);
    }

    if let Some(extra_component) = request_line_parts.next() {
        return Err(ParseError::UnexpectedRequestLineComponent(
            extra_component.to_string(),
        ));
    }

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
        let (name, value) = match line.split_once(':') {
            Some((name, value)) => (name, value),
            None => return Err(ParseError::MalformedHeader),
        };

        // header name validation
        if name.is_empty()
            || name.trim() != name
            || !name.chars().all(|character| {
                character.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(character)
            })
        {
            return Err(ParseError::MalformedHeader);
        }
        parsed_headers.push((name.to_string(), value.trim().to_string()));
    }

    let content_length_count = parsed_headers
        .iter()
        .filter(|(key, _)| key.eq_ignore_ascii_case("Content-Length"))
        .count();

    if content_length_count > 1 {
        return Err(ParseError::DuplicateContentLength);
    }

    let content_length_header = parsed_headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case("Content-Length"));

    let content_length = content_length_header.map(|(_, value)| value.parse::<usize>());

    let transfer_encoding = parsed_headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case("transfer-encoding"));

    if transfer_encoding.is_some() {
        return Err(ParseError::TransferEncodingUnsupported);
    }

    // http 1.1 host requirement protocol.
    if parsed_http_version == HttpVersion::Http11 {
        let host_header_count = parsed_headers
            .iter()
            .filter(|(key, _)| key.eq_ignore_ascii_case("host"))
            .count();

        if host_header_count > 1 {
            return Err(ParseError::DuplicateHost);
        }

        let host_header = parsed_headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case("host"));

        if host_header.is_none() {
            return Err(ParseError::MissingHost);
        }

        if let Some((_, value)) = host_header
            && value.is_empty()
        {
            return Err(ParseError::EmptyHost);
        }
    }

    // This match is now the final expression of the function.
    // Every branch returns Result<bool, ParseError>.

    let parsed_body = match content_length {
        Some(Ok(length)) => {
            if body.len() < length {
                return Ok(None);
            }
            &body[..length]
        }

        Some(Err(error)) => {
            return Err(ParseError::InvalidContentLength(error));
        }

        None => &[],
    };

    let request_struct = Request {
        method: parsed_methods,
        path: request_target.to_string(),
        http_version: parsed_http_version,
        headers: parsed_headers,
        body: parsed_body.to_vec(),
    };

    Ok(Some(request_struct))
}
