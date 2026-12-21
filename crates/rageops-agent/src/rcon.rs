use std::time::Duration;
use thiserror::Error;
use tokio::net::UdpSocket;
use tokio::time::timeout;

const RCON_PREFIX: &[u8] = b"\xff\xff\xff\xff";
const MAX_COMMAND_LEN: usize = 512;

#[derive(Debug, Error)]
pub enum RconError {
    #[error("command exceeds {MAX_COMMAND_LEN} bytes")]
    CommandTooLong,
    #[error("command is empty")]
    EmptyCommand,
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("rcon timeout waiting for server response")]
    Timeout,
    #[error("invalid rcon password")]
    InvalidPassword,
}

pub async fn send_rcon(
    addr: &str,
    password: &str,
    command: &str,
    initial_timeout: Duration,
) -> Result<String, RconError> {
    let trimmed = command.trim();
    if trimmed.is_empty() {
        return Err(RconError::EmptyCommand);
    }
    if trimmed.len() > MAX_COMMAND_LEN {
        return Err(RconError::CommandTooLong);
    }

    let bind_addr = match addr.parse::<std::net::SocketAddr>() {
        Ok(sa) if sa.ip().is_loopback() && sa.is_ipv6() => "[::1]:0",
        Ok(sa) if sa.ip().is_loopback() => "127.0.0.1:0",
        _ => "0.0.0.0:0",
    };
    let socket = UdpSocket::bind(bind_addr).await?;
    socket.connect(addr).await?;

    let mut packet = Vec::with_capacity(RCON_PREFIX.len() + 6 + password.len() + trimmed.len());
    packet.extend_from_slice(RCON_PREFIX);
    packet.extend_from_slice(b"rcon ");
    packet.extend_from_slice(password.as_bytes());
    packet.push(b' ');
    packet.extend_from_slice(trimmed.as_bytes());

    socket.send(&packet).await?;

    let mut chunks = Vec::new();
    let mut buf = vec![0u8; 65535];

    match timeout(initial_timeout, socket.recv(&mut buf)).await {
        Ok(Ok(n)) if n >= 4 => chunks.push(buf[4..n].to_vec()),
        Ok(Ok(_)) => {}
        Ok(Err(e)) => return Err(RconError::Io(e)),
        Err(_) => return Err(RconError::Timeout),
    }

    let drain_window = Duration::from_millis(250);
    while let Ok(Ok(n)) = timeout(drain_window, socket.recv(&mut buf)).await {
        if n >= 4 {
            chunks.push(buf[4..n].to_vec());
        }
    }

    let mut combined = String::new();
    for chunk in chunks {
        let text = String::from_utf8_lossy(&chunk);
        combined.push_str(text.strip_prefix("print\n").unwrap_or(&text));
    }

    let clean = strip_cfx_colors(&combined).trim_end().to_string();
    if clean == "Invalid password." {
        return Err(RconError::InvalidPassword);
    }
    if clean.trim() == trimmed {
        return Ok(String::new());
    }

    Ok(clean)
}

pub fn strip_cfx_colors(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '^'
            && let Some(next) = chars.peek()
            && next.is_ascii_digit()
        {
            chars.next();
            continue;
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_cfx_color_codes() {
        assert_eq!(
            strip_cfx_colors("^2Started ^7example-lobbies ^1(ok)^0"),
            "Started example-lobbies (ok)"
        );
        assert_eq!(strip_cfx_colors("keep^caret"), "keep^caret");
    }

    #[tokio::test]
    async fn exchanges_rcon_packets_over_loopback_udp() {
        let server = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let addr = server.local_addr().unwrap().to_string();

        let srv_task = tokio::spawn(async move {
            let mut buf = [0u8; 1024];
            let (n, peer) = server.recv_from(&mut buf).await.unwrap();
            assert!(buf[..n].starts_with(b"\xff\xff\xff\xffrcon pass status"));
            let mut reply = b"\xff\xff\xff\xffprint\n^2server online".to_vec();
            server.send_to(&reply, peer).await.unwrap();
            reply.clear();
        });

        let out = send_rcon(&addr, "pass", "status", Duration::from_secs(2))
            .await
            .unwrap();
        assert_eq!(out, "server online");
        srv_task.await.unwrap();
    }
}
