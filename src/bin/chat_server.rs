use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast;

const MAX_CLIENTS: usize = 100;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let (tx, _rx) = broadcast::channel::<Vec<u8>>(MAX_CLIENTS);
    let listener = TcpListener::bind("127.0.0.1:8081").await?;
    tracing::info!("Chat server listening on :8081");

    loop {
        let (socket, addr) = listener.accept().await?;
        tracing::info!("New connection from {}", addr);
        let tx = tx.clone();
        tokio::spawn(handle_connection(socket, tx));
    }
}

async fn handle_connection(mut socket: TcpStream, tx: broadcast::Sender<Vec<u8>>) {
    let mut rx = tx.subscribe();
    let mut buf = vec![0u8; 4096];

    loop {
        tokio::select! {
            // data from this client -> broadcast to everyone
            result = socket.read(&mut buf) => {
                match result {
                    Ok(0) => break,
                    Ok(n) => { let _ = tx.send(buf[..n].to_vec());},
                    Err(_) => break,
                }
            }

            // message from another client -> send to this socket
            msg = rx.recv() => {
                match msg {
                    Ok(data) => {if socket.write_all(&data).await.is_err() {break;} },
                    Err(_) => break,
                }
            }
        }
    }
}
