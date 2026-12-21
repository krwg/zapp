use std::io::{self, BufRead, BufReader, Write};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use interprocess::local_socket::Stream as LocalStream;

const MAX_LINE: usize = 1024 * 1024;

pub fn write_line(stream: &mut LocalStream, line: &str) -> io::Result<()> {
    writeln!(stream, "{line}")?;
    stream.flush()
}

pub fn read_line(stream: &mut LocalStream) -> io::Result<String> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    let n = reader.read_line(&mut line)?;
    if n == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "pipe closed before a response line",
        ));
    }
    if line.len() > MAX_LINE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "pipe line exceeded 1 MiB",
        ));
    }
    Ok(line)
}

pub fn write_line_timeout(
    stream: LocalStream,
    line: String,
    timeout: Duration,
) -> io::Result<LocalStream> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut stream = stream;
        let result = write_line(&mut stream, &line).map(|_| stream);
        let _ = tx.send(result);
    });
    match rx.recv_timeout(timeout) {
        Ok(result) => result,
        Err(mpsc::RecvTimeoutError::Timeout) => Err(io::Error::new(
            io::ErrorKind::TimedOut,
            format!("pipe write timed out after {}ms", timeout.as_millis()),
        )),
        Err(mpsc::RecvTimeoutError::Disconnected) => Err(io::Error::new(
            io::ErrorKind::BrokenPipe,
            "pipe write thread ended",
        )),
    }
}

pub fn read_line_timeout(
    stream: LocalStream,
    timeout: Duration,
) -> io::Result<(LocalStream, String)> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut stream = stream;
        let result = read_line(&mut stream).map(|line| (stream, line));
        let _ = tx.send(result);
    });
    match rx.recv_timeout(timeout) {
        Ok(result) => result,
        Err(mpsc::RecvTimeoutError::Timeout) => Err(io::Error::new(
            io::ErrorKind::TimedOut,
            format!("pipe read timed out after {}ms", timeout.as_millis()),
        )),
        Err(mpsc::RecvTimeoutError::Disconnected) => Err(io::Error::new(
            io::ErrorKind::BrokenPipe,
            "pipe read thread ended",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use interprocess::local_socket::{prelude::*, ListenerOptions};
    use std::time::Instant;

    #[test]
    fn blocking_pipe_roundtrip_with_timeout() {
        let name = format!(
            "zapp-pipe-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let ns = name
            .clone()
            .to_ns_name::<interprocess::local_socket::GenericNamespaced>()
            .unwrap();
        let listener = ListenerOptions::new().name(ns.clone()).create_sync().unwrap();
        let server = thread::spawn(move || {
            let mut stream = listener.incoming().next().unwrap().unwrap();
            let line = read_line(&mut stream).unwrap();
            assert_eq!(line.trim(), "ping");
            write_line(&mut stream, r#"{"ok":true}"#).unwrap();
        });

        let started = Instant::now();
        let client = LocalStream::connect(ns).unwrap();
        let client = write_line_timeout(client, "ping".into(), Duration::from_secs(2)).unwrap();
        let (_client, line) = read_line_timeout(client, Duration::from_secs(2)).unwrap();
        assert_eq!(line.trim(), r#"{"ok":true}"#);
        assert!(started.elapsed() < Duration::from_secs(2));
        server.join().unwrap();
    }
}
