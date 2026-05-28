use tokio::net::UdpSocket;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let socket = UdpSocket::bind("0.0.0.0:8082").await?;
    tracing::info!("UDP echo listening on :8082");

    let mut buf = vec![0u8; 4096];

    loop {
        let (n, addr) = socket.recv_from(&mut buf).await?;
        tracing::info!(%addr, bytes = n, "Received datagram");
        socket.send_to(&buf[..n], addr).await?;
    }
}
