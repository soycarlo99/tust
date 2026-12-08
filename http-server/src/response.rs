use std::io::{self, Write};

#[derive(Debug, Clone, Copy)]
pub enum Status {
    Ok,
    BadRequest,
    NotFound,
    ContentTooLarge,
}

impl Status {
    fn as_str(self) -> &'static str {
        match self {
            Status::Ok => "200 OK",
            Status::BadRequest => "400 Bad Request",
            Status::NotFound => "404 Not Found",
            Status::ContentTooLarge => "413 Content Too Large",
        }
    }
}

#[derive(Debug)]
pub struct Response {
    status: Status,
    content_type: &'static str,
    body: Vec<u8>,
}

impl Response {
    pub fn html(body: &str) -> Self {
        Self {
            status: Status::Ok,
            content_type: "text/html; charset=utf-8",
            body: body.into(),
        }
    }

    pub fn text(status: Status, body: impl Into<Vec<u8>>) -> Self {
        Self {
            status,
            content_type: "text/plain; charset=utf-8",
            body: body.into(),
        }
    }

    pub fn write_to(&self, writer: &mut impl Write) -> io::Result<()> {
        let head = format!(
            "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            self.status.as_str(),
            self.content_type,
            self.body.len(),
        );
        writer.write_all(head.as_bytes())?;
        writer.write_all(&self.body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_status_headers_and_body() {
        let mut output = Vec::new();
        Response::text(Status::NotFound, "not found")
            .write_to(&mut output)
            .unwrap();

        let expected = "HTTP/1.1 404 Not Found\r\n\
                        Content-Type: text/plain; charset=utf-8\r\n\
                        Content-Length: 9\r\n\
                        Connection: close\r\n\
                        \r\n\
                        not found";
        assert_eq!(String::from_utf8(output).unwrap(), expected);
    }
}
