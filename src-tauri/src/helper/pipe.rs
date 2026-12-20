use std::io::{self, Read, Write};
use std::time::{Duration, Instant};

use interprocess::local_socket::{prelude::*, Stream as LocalStream};

const MAX_LINE: usize = 1024 * 1024;

pub fn write_line_timeout(
    stream: &mut LocalStream,
    line: &str,
    timeout: Duration,
) -> io::Result<()> {
    stream.set_nonblocking(true)?;
    let mut payload = line.as_bytes().to_vec();
    if !payload.ends_with(b"\n") {
        payload.push(b'\n');
    }
    let deadline = Instant::now() + timeout;
    let mut written = 0;
    while written < payload.len() {
        if Instant::now() >= deadline {
            let _ = stream.set_nonblocking(false);
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("pipe write timed out after {}ms", timeout.as_millis()),
            ));
        }
        match stream.write(&payload[written..]) {
            Ok(0) => {
                let _ = stream.set_nonblocking(false);
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "pipe closed while writing",
                ));
            }
            Ok(n) => written += n,
            Err(e)
                if e.kind() == io::ErrorKind::WouldBlock
                    || e.kind() == io::ErrorKind::TimedOut =>
            {
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => {
                let _ = stream.set_nonblocking(false);
                return Err(e);
            }
        }
    }
    let _ = stream.flush();
    let _ = stream.set_nonblocking(false);
    Ok(())
}

pub fn read_line_timeout(stream: &mut LocalStream, timeout: Duration) -> io::Result<String> {
    stream.set_nonblocking(true)?;
    let deadline = Instant::now() + timeout;
    let mut buf = Vec::new();
    let mut tmp = [0u8; 512];
    loop {
        if Instant::now() >= deadline {
            let _ = stream.set_nonblocking(false);
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("pipe read timed out after {}ms", timeout.as_millis()),
            ));
        }
        match stream.read(&mut tmp) {
            Ok(0) => {
                let _ = stream.set_nonblocking(false);
                if buf.is_empty() {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "pipe closed before a response line",
                    ));
                }
                break;
            }
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                if buf.len() > MAX_LINE {
                    let _ = stream.set_nonblocking(false);
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "pipe line exceeded 1 MiB",
                    ));
                }
                if buf.contains(&b'\n') {
                    break;
                }
            }
            Err(e)
                if e.kind() == io::ErrorKind::WouldBlock
                    || e.kind() == io::ErrorKind::TimedOut =>
            {
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => {
                let _ = stream.set_nonblocking(false);
                return Err(e);
            }
        }
    }
    let _ = stream.set_nonblocking(false);
    if let Some(pos) = buf.iter().position(|&b| b == b'\n') {
        buf.truncate(pos);
    }
    if buf.last() == Some(&b'\r') {
        buf.pop();
    }
    String::from_utf8(buf).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}
