use std::fs;

pub fn serve_file(path: &str) -> std::io::Result<Vec<u8>> {
    let file_path = match path {
        path if path.contains("..") => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Path traversal is not allowed",
            ));
        }
        "/" => "public/index.html",
        "/style.css" => "public/style.css",
        _ => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "File not found",
            ));
        }
    };
    let contents = fs::read(file_path)?;

    Ok(contents)
}
