use crate::resp::{Command, Response};
use crate::store::Store;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

pub async fn handle_connection(mut stream: TcpStream, store: Store) -> anyhow::Result<()> {
    let (reader, mut writer) = stream.split();
    let mut buf_reader = BufReader::new(reader);
    let mut line = String::new();

    loop {
        line.clear();
        match buf_reader.read_line(&mut line).await {
            Ok(0) => break,
            Ok(_) => {
                let cmd = match crate::resp::parse_command(&line) {
                    Ok(cmd) => cmd,
                    Err(e) => {
                        let resp = Response::Error(e);
                        writer.write_all(resp.encode().as_bytes()).await?;
                        continue;
                    }
                };

                let response = match cmd {
                    Command::Ping => Response::Simple("PONG".to_string()),
                    Command::Set { key, value } => {
                        store.set(key, value);
                        Response::Simple("OK".to_string())
                    }
                    Command::Get { key } => match store.get(&key) {
                        Some(value) => Response::Bulk(Some(value)),
                        None => Response::Bulk(None),
                    },
                    Command::Del { key } => {
                        let deleted = store.del(&key);
                        Response::Integer(if deleted { 1 } else { 0 })
                    }
                    Command::Exists { key } => {
                        let exists = store.exists(&key);
                        Response::Integer(if exists { 1 } else { 0 })
                    }
                };

                writer.write_all(response.encode().as_bytes()).await?;
            }
            Err(e) => {
                eprintln!("Error reading from connection: {}", e);
                break;
            }
        }
    }

    Ok(())
}
