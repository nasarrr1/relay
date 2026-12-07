pub struct Response {
    pub status_code: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub content_length: Option<usize>,
}

impl Response {
    pub fn serialize(&self) -> Vec<u8> {
        // handle serializing for the response
        let mut response = String::new();
        response.push_str(&format!(
            "HTTP/1.1 {} {}\r\n",
            self.status_code,
            self.reason_phrase()
        ));

        for (key, value) in &self.headers {
            if key.eq_ignore_ascii_case("content-length") {
                continue;
            }
            response.push_str(&format!("{key}: {value}\r\n"))
        }
        let content_length = self.content_length.unwrap_or(self.body.len());

        response.push_str(&format!("Content-Length: {content_length}\r\n"));
        response.push_str("\r\n");

        let mut response_bytes = response.into_bytes();
        response_bytes.extend_from_slice(&self.body);

        response_bytes
    }

    pub fn reason_phrase(&self) -> &'static str {
        match self.status_code {
            200 => "OK",
            201 => "Created",
            204 => "No Content",
            301 => "Moved Permanently",
            400 => "Bad Request",
            403 => "Forbidden",
            404 => "Not Found",
            405 => "Method Not Allowed",
            500 => "Internal Server Error",
            501 => "Not Implemented",
            503 => "Service Unavailable",
            _ => "Unknown Status",
        }
    }
}
