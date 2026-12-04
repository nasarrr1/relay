pub enum ParseError {
    InvalidUtf8(std::str::Utf8Error),
    InvalidContentLength(std::num::ParseIntError),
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

pub fn parse_request(request_buffer: &[u8]) -> Result<bool, ParseError> {
    let request_separator = b"\r\n\r\n";
    let request_line_separator = b"\r\n";

    let separator_position = request_buffer
        .windows(request_separator.len())
        .position(|window| window == request_separator);

    // If the header terminator hasn't arrived yet, the request is incomplete.
    // Return immediately instead of nesting everything inside another if let.
    let Some(separator_position) = separator_position else {
        return Ok(false);
    };

    let headers = &request_buffer[..separator_position];
    let body = &request_buffer[separator_position + request_separator.len()..];

    let request_line_position = headers
        .windows(request_line_separator.len())
        .position(|window| window == request_line_separator);

    // Same principle: if we haven't received the request-line separator,
    // we need more data.
    let Some(request_line_position) = request_line_position else {
        return Ok(false);
    };

    let request_line = &headers[..request_line_position];
    let remaining_headers = &headers[request_line_position + request_line_separator.len()..];

    let request_line_str = std::str::from_utf8(request_line)?;

    let mut request_line_parts = request_line_str.split_whitespace();

    let methods = request_line_parts.next();
    let request_target = request_line_parts.next();
    let http_version = request_line_parts.next();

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
            if body.len() == length {
                Ok(true)
            } else if body.len() < length {
                Ok(false)
            } else {
                // Extra bytes exist. Treat as complete for this milestone.
                Ok(true)
            }
        }

        Some(Err(error)) => Err(ParseError::InvalidContentLength(error)),

        // No Content-Length means no body in our current basic implementation.
        None => Ok(true),
    }
}
