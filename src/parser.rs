pub fn parse_request(request_buffer: &[u8]) -> Result<(), std::str::Utf8Error> {
    // declare the separator between each and every HTTP request
    let request_separator = b"\r\n\r\n";
    let request_line_separator = b"\r\n";

    // Find the position of the HTTP header terminator (\r\n\r\n)
    // by searching for matching byte windows throughout the buffer.
    let separator_position = request_buffer
        .windows(request_separator.len())
        .position(|window| window == request_separator);

    // if the request separator is valid we get the headers and the body of the request
    if let Some(separator_position) = separator_position {
        let headers = &request_buffer[..separator_position];
        let body = &request_buffer[separator_position + request_separator.len()..];

        let request_line_position = headers
            .windows(request_line_separator.len())
            .position(|window| window == request_line_separator);

        // if the request line separator is valid we get the request line components
        if let Some(request_line_position) = request_line_position {
            let request_line = &headers[..request_line_position];
            let remianing_headers =
                &headers[request_line_position + request_line_separator.len()..];

            // parse request_line into a &str
            let request_line_str = std::str::from_utf8(request_line)?;

            let mut request_line_parts = request_line_str.split_whitespace();

            // extracting request line components
            let methods = request_line_parts.next();
            let request_target = request_line_parts.next();
            let http_version = request_line_parts.next();

            // converting remianing_headers to &str

            let remianing_headers_str = std::str::from_utf8(remianing_headers)?;

            let mut parsed_headers: Vec<(String, String)> = Vec::new();
            let header_lines = remianing_headers_str.lines();

            for line in header_lines {
                if let Some((name, value)) = line.split_once(':') {
                    parsed_headers.push((name.to_string(), value.trim().to_string()));
                }
            }
        }
    }
    Ok(())
}
