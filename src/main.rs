use std::{
    env,
    error::Error,
    io::{self, IsTerminal, Read, Write, stdout},
    net::{IpAddr, SocketAddr, TcpStream},
};

use crate::http::{ChunkReader, read_headers};

mod http;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const REQUEST: &[u8] = b"GET /screencast.mjpeg HTTP/1.1\r\n\r\n";

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let Some(ip) = args.next() else {
        eprintln!("No device IP supplied");
        return Ok(());
    };

    let address = SocketAddr::new(ip.parse::<IpAddr>()?, 8080);
    let mut socket = TcpStream::connect(address)?;
    socket.write_all(REQUEST)?;
    socket.flush()?;

    read_headers(&mut socket, |_, _| {})?;
    let mut chunk = ChunkReader::new(socket)?;

    let mut length = 0;
    read_headers(&mut chunk, |name, value| {
        if name == "Content-Length" {
            length = value.parse().unwrap();
        }
    })?;

    let mut out = stdout();
    if out.is_terminal() {
        eprintln!("Connection successful. Redirect or pipe output to receive image data.");
        return Ok(());
    }

    io::copy(&mut chunk.take(length), &mut out)?;
    Ok(())
}
