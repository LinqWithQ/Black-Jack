use tokio::net::UdpSocket;
use tokio::time::{timeout, Duration};

use std::collections::HashMap;
use std::process::Stdio;
use std::io::{Error, ErrorKind};
use tokio::process::Command;
use tokio::io::{AsyncBufReadExt, BufReader};

use black_jack::house::protocol::*;

const IDLE_TIMEOUT: Duration = Duration::from_secs(60);
const STANDARD_TIMEOUT: Duration = Duration::from_millis(50);

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let socket = UdpSocket::bind("127.0.0.1:0").await?;
    println!("{}", socket.local_addr()?.port());
    let mut buffer = [0u8; 256];
    let mut tables: HashMap<u16, String> = HashMap::new();
    let mut exits = tokio::task::JoinSet::new();
    loop {
        let received: Result<Result<(usize, std::net::SocketAddr), Error>, tokio::time::error::Elapsed> = tokio::select! {
            // check if any table server terminated
            Some(done) = exits.join_next() => {
                match done {
                    Ok((port, Ok(_))) => {
                        tables.remove(&port);
                    }
                    Ok((port, Err(e))) => {
                        tables.remove(&port);
                        eprintln!("Wait failed for {port}: {e}");
                    }
                    Err(e) => {
                        eprintln!("Watcher failed: {e}");
                    }
                }
                continue;
            }

            // self terminate if idle
            result = timeout(
                IDLE_TIMEOUT,
                socket.recv_from(&mut buffer)
            ) => result,
        };

        // termination condition
        let can_shutdown = tables.is_empty() && exits.is_empty();

        match received {
            Ok(result) => {
                let (len, sender) = result?;

                // filter incoming packages from internet
                if !sender.ip().is_loopback() {
                    continue;
                }

                // for discovery and ping
                if &buffer[..len] == DISCOVER {
                    socket.send_to(DISCOVER_ACK, sender).await?;
                }

                // create new table
                if &buffer[..len] == BASIC_TABLE {
                    let (table_port, mut child) = match create_table(
                        socket.local_addr()?.port()
                    ).await {
                        Ok(result) => result,
                        Err(e) => {
                            eprintln!("Failed to create table: {e}");
                            socket.send_to(b"failed", sender).await?;
                            continue;
                        }
                    };

                    exits.spawn(async move {
                        (table_port, child.wait().await)
                    });

                    tables.insert(table_port, "basic table".to_string());
                    socket.send_to(&table_port.to_string().into_bytes(), sender).await?;
                }

                // list all existing tables
                if &buffer[..len] == LIST_TABLES {
                    let response = get_table_list(&tables);
                    socket.send_to(response.as_bytes(), sender).await.ok();
                }
            }
            Err(_) => {
                if !can_shutdown {
                    continue;
                }
                eprintln!("Idle for 1 minute. Shutting down.");
                break;
            }
        }
    }

    Ok(())
}

async fn create_table(port: u16) -> std::io::Result<(u16, tokio::process::Child)> {
    let mut child = Command::new(concat!(env!("OUT_DIR"), "/BasicTableServer"))
        .arg(port.to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()?;

    let stdout = child.stdout.take().unwrap();
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();

    // read port number
    timeout(
        STANDARD_TIMEOUT,
        reader.read_line(&mut line),
    ).await
        .map_err(|_| Error::new(
            ErrorKind::TimedOut,
            "Table startup timed out",
        ))??;
    let table_port = line.trim().parse::<u16>()
        .map_err(|e| Error::new(ErrorKind::InvalidData, e))?;

    Ok((table_port, child))
}

fn get_table_list(tables: &HashMap<u16, String>) -> String {
    if tables.is_empty() {
        return "no active table".to_string();
    }

    let mut response = String::new();

    for (table_port, table_name) in tables {
        response.push_str(&format!("{table_port}: {table_name}\n"));
    }

    response
}