//! The turning away of a connection there is no room for.

use super::busy::busy;
use super::limits::Limits;
use super::unserved::Unserved;
use tokio::net::TcpStream;

/// `stream` answered 503 with Retry-After, its request unread, and closed. The answer is written within `limits.read()`, so a peer that takes
/// none cannot hold the task.
///
/// # Errors
/// `Untaken` past the deadline; `Socket` with the write's failure.
pub async fn turned_away(stream: TcpStream, limits: Limits) -> Result<(), Unserved> {
    let written = async {
        let answer = busy();
        let mut rest = answer.as_bytes();
        while !rest.is_empty() {
            stream.writable().await?;
            match stream.try_write(rest) {
                Ok(count) => rest = rest.get(count..).ok_or(std::io::ErrorKind::WriteZero)?,
                Err(failed) if failed.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(failed) => return Err(failed),
            }
        }
        Ok::<(), std::io::Error>(())
    };
    tokio::time::timeout(limits.read, written).await.map_err(|_elapsed| Unserved::Untaken)?.map_err(Unserved::Socket)
}
