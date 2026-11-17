use std::{io, net::SocketAddr};

use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines},
    net::{
        TcpListener, TcpStream,
        tcp::{OwnedReadHalf, OwnedWriteHalf},
    },
    sync::broadcast::{self, error::RecvError},
};

const ROOM_CAPACITY: usize = 100;

#[derive(Debug, Clone)]
struct Message {
    sender: SocketAddr,
    text: String,
}

struct Client {
    name: String,
    addr: SocketAddr,
    lines: Lines<BufReader<OwnedReadHalf>>,
    writer: OwnedWriteHalf,
    room: broadcast::Sender<Message>,
    inbox: broadcast::Receiver<Message>,
}

pub async fn run(listener: TcpListener) {
    let (room, _) = broadcast::channel(ROOM_CAPACITY);

    loop {
        match listener.accept().await {
            Ok((stream, addr)) => {
                let room = room.clone();
                tokio::spawn(async move {
                    if let Err(error) = handle_client(stream, addr, room).await {
                        eprintln!("lost connection to {addr}: {error}");
                    }
                });
            }
            Err(error) => eprintln!("could not accept a client: {error}"),
        }
    }
}

async fn handle_client(
    stream: TcpStream,
    addr: SocketAddr,
    room: broadcast::Sender<Message>,
) -> io::Result<()> {
    let (reader, mut writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();

    writer.write_all(b"What is your name?\n").await?;
    let Some(line) = lines.next_line().await? else {
        return Ok(());
    };
    let name = match line.trim() {
        "" => "anonymous".to_string(),
        name => name.to_string(),
    };

    let inbox = room.subscribe();
    let mut client = Client {
        name,
        addr,
        lines,
        writer,
        room,
        inbox,
    };

    client.send(&format!("Welcome, {}!", client.name)).await?;
    client.broadcast(format!("* {} joined", client.name));

    let result = client.chat().await;
    client.broadcast(format!("* {} left", client.name));
    result
}

impl Client {
    async fn chat(&mut self) -> io::Result<()> {
        loop {
            tokio::select! {
                line = self.lines.next_line() => match line? {
                    Some(text) => self.broadcast(format!("{}: {text}", self.name)),
                    None => return Ok(()),
                },
                message = self.inbox.recv() => match message {
                    Ok(message) if message.sender == self.addr => {}
                    Ok(message) => self.send(&message.text).await?,
                    Err(RecvError::Lagged(missed)) => {
                        self.send(&format!("* you missed {missed} messages")).await?;
                    }
                    Err(RecvError::Closed) => return Ok(()),
                },
            }
        }
    }

    async fn send(&mut self, text: &str) -> io::Result<()> {
        self.writer.write_all(format!("{text}\n").as_bytes()).await
    }

    fn broadcast(&self, text: String) {
        let message = Message {
            sender: self.addr,
            text,
        };
        let _ = self.room.send(message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn join(
        addr: SocketAddr,
        name: &str,
    ) -> (Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf) {
        let (reader, mut writer) = TcpStream::connect(addr).await.unwrap().into_split();
        let mut lines = BufReader::new(reader).lines();

        assert_eq!(next(&mut lines).await, "What is your name?");
        writer
            .write_all(format!("{name}\n").as_bytes())
            .await
            .unwrap();
        assert_eq!(next(&mut lines).await, format!("Welcome, {name}!"));

        (lines, writer)
    }

    async fn next(lines: &mut Lines<BufReader<OwnedReadHalf>>) -> String {
        lines.next_line().await.unwrap().expect("connection closed")
    }

    #[tokio::test]
    async fn clients_see_each_other_join_talk_and_leave() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(run(listener));

        let (mut alice_lines, _alice_writer) = join(addr, "alice").await;
        let (bob_lines, mut bob_writer) = join(addr, "bob").await;
        assert_eq!(next(&mut alice_lines).await, "* bob joined");

        bob_writer.write_all(b"hi there\n").await.unwrap();
        assert_eq!(next(&mut alice_lines).await, "bob: hi there");

        drop((bob_lines, bob_writer));
        assert_eq!(next(&mut alice_lines).await, "* bob left");
    }
}
