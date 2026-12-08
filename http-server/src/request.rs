use std::{
    collections::HashMap,
    io::{self, BufRead, Read},
};

const MAX_HEAD_SIZE: u64 = 8 * 1024;
const MAX_BODY_SIZE: usize = 1024 * 1024;

#[derive(Debug)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub body: Vec<u8>,
}

#[derive(Debug)]
pub enum RequestError {
    Malformed(&'static str),
    BodyTooLarge,
    Io(io::Error),
}

impl From<io::Error> for RequestError {
    fn from(error: io::Error) -> Self {
        RequestError::Io(error)
    }
}

impl Request {
    pub fn read_from(mut reader: impl BufRead) -> Result<Self, RequestError> {
        let mut head = reader.by_ref().take(MAX_HEAD_SIZE).lines();

        let request_line = head
            .next()
            .ok_or(RequestError::Malformed("request is empty"))??;
        let (method, path) = parse_request_line(&request_line)?;

        let mut headers = HashMap::new();
        loop {
            let line = head.next().ok_or(RequestError::Malformed(
                "headers are incomplete or too large",
            ))??;
            if line.is_empty() {
                break;
            }
            let (name, value) = line
                .split_once(':')
                .ok_or(RequestError::Malformed("header has no colon"))?;
            headers.insert(name.to_ascii_lowercase(), value.trim().to_string());
        }

        let body_size = match headers.get("content-length") {
            Some(value) => value
                .parse()
                .map_err(|_| RequestError::Malformed("invalid Content-Length"))?,
            None => 0,
        };
        if body_size > MAX_BODY_SIZE {
            return Err(RequestError::BodyTooLarge);
        }
        let mut body = vec![0; body_size];
        reader.read_exact(&mut body)?;

        Ok(Self { method, path, body })
    }
}

fn parse_request_line(line: &str) -> Result<(String, String), RequestError> {
    let parts: Vec<&str> = line.split(' ').collect();

    match parts[..] {
        [method, target, "HTTP/1.1" | "HTTP/1.0"] => {
            let path = target.split('?').next().unwrap_or(target);
            Ok((method.to_string(), path.to_string()))
        }
        _ => Err(RequestError::Malformed("invalid request line")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(raw: &str) -> Result<Request, RequestError> {
        Request::read_from(raw.as_bytes())
    }

    #[test]
    fn parses_a_get_request() {
        let request = parse("GET /health?verbose=1 HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();

        assert_eq!(request.method, "GET");
        assert_eq!(request.path, "/health");
        assert!(request.body.is_empty());
    }

    #[test]
    fn reads_exactly_the_body_it_was_promised() {
        let request =
            parse("POST /echo HTTP/1.1\r\ncontent-LENGTH: 5\r\n\r\nhello, ignored").unwrap();

        assert_eq!(request.body, b"hello");
    }

    #[test]
    fn rejects_malformed_requests() {
        let requests = [
            "",
            "GET /\r\n\r\n",
            "GET / HTTP/1.1\r\nHost: localhost\r\n",
            "GET / HTTP/1.1\r\nno colon here\r\n\r\n",
            "POST / HTTP/1.1\r\nContent-Length: five\r\n\r\n",
        ];

        for raw in requests {
            let result = parse(raw);
            assert!(
                matches!(result, Err(RequestError::Malformed(_))),
                "{raw:?} gave {result:?}"
            );
        }
    }

    #[test]
    fn rejects_requests_that_are_too_large() {
        let long_header = "a".repeat(MAX_HEAD_SIZE as usize);
        let result = parse(&format!("GET / HTTP/1.1\r\nX-Long: {long_header}\r\n\r\n"));
        assert!(matches!(result, Err(RequestError::Malformed(_))));

        let body_size = MAX_BODY_SIZE + 1;
        let result = parse(&format!(
            "POST / HTTP/1.1\r\nContent-Length: {body_size}\r\n\r\n"
        ));
        assert!(matches!(result, Err(RequestError::BodyTooLarge)));
    }
}
