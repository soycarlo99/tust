mod request;
mod response;

use std::{
    io::{self, BufReader},
    net::{TcpListener, TcpStream},
    thread,
    time::Duration,
};

use request::{Request, RequestError};
use response::{Response, Status};

const ADDRESS: &str = "127.0.0.1:8080";
const WORKERS: usize = 4;
const TIMEOUT: Duration = Duration::from_secs(5);

fn main() -> io::Result<()> {
    let listener = TcpListener::bind(ADDRESS)?;
    println!("HTTP server listening on http://{ADDRESS}");

    thread::scope(|scope| {
        for _ in 0..WORKERS {
            scope.spawn(|| run_worker(&listener));
        }
    });
    Ok(())
}

fn run_worker(listener: &TcpListener) {
    for stream in listener.incoming() {
        if let Err(error) = stream.and_then(handle_connection) {
            eprintln!("connection failed: {error}");
        }
    }
}

fn handle_connection(mut stream: TcpStream) -> io::Result<()> {
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;

    let response = match Request::read_from(BufReader::new(&stream)) {
        Ok(request) => route(request),
        Err(RequestError::Malformed(reason)) => Response::text(Status::BadRequest, reason),
        Err(RequestError::BodyTooLarge) => {
            Response::text(Status::ContentTooLarge, "body is too large")
        }
        Err(RequestError::Io(error)) => return Err(error),
    };
    response.write_to(&mut stream)
}

fn route(request: Request) -> Response {
    match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/") => Response::html(include_str!("index.html")),
        ("GET", "/health") => Response::text(Status::Ok, "ok"),
        ("POST", "/echo") => Response::text(Status::Ok, request.body),
        _ => Response::text(Status::NotFound, "not found"),
    }
}
