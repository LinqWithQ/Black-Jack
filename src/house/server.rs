use tokio::net::UdpSocket;
use tokio::time::{timeout, Duration};

use std::collections::HashMap;
use std::process::Stdio;
use std::io::{Error, ErrorKind};
use tokio::process::Command;
use tokio::io::{AsyncBufReadExt, BufReader};

const IDLE_TIMEOUT: Duration = Duration::from_secs(60);

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let socket = UdpSocket::bind("127.0.0.1:0").await?;
    println!("{}", socket.local_addr()?.port());
    let mut current = [0u8; 256];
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
                socket.recv_from(&mut current)
            ) => result,
        };

        // termination condition
        let can_shutdown = tables.is_empty() && exits.is_empty();

        match received {
            Ok(result) => {
                let (len, sender) = result?;

                if &current[..len] == b"BLACK JACK?" {
                    socket.send_to(b"BLACK JACK!", sender).await?;
                }

                if &current[..len] == b"PING" {
                    socket.send_to(b"PONG", sender).await?;
                }

                if &current[..len] == b"default table" {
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

                    tables.insert(table_port, "default table".to_string());
                    socket.send_to(&table_port.to_string().into_bytes(), sender).await?;
                }

                if &current[..len] == b"list" {
                    if !tables.is_empty() {
                        for (table_port, table_name) in &tables {
                            let response = format!("{}: {}\n", table_port, table_name);
                            socket.send_to(response.as_bytes(), sender).await.ok();
                        }
                    } else {
                        let response = format!("no active table");
                        socket.send_to(response.as_bytes(), sender).await.ok();
                    }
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
    let mut child = Command::new(concat!(env!("OUT_DIR"), "/table"))
        .arg(port.to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()?;

    let stdout = child.stdout.take().unwrap();
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();

    // read port number
    reader.read_line(&mut line).await?;
    let table_port = line.trim().parse::<u16>()
        .map_err(|e| Error::new(ErrorKind::InvalidData, e))?;

    // read READY
    line.clear();
    reader.read_line(&mut line).await?;
    if line.trim() != "READY" {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "Table failed to initialize",
        ));
    }

    Ok((table_port, child))
}
