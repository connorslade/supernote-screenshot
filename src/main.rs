use std::{
    error::Error,
    fs,
    io::{Read, Write},
    net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const HOST: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 111)), 8080);

const REQUEST: &[u8] = b"GET /screencast.mjpeg HTTP/1.1\r\n\r\n";

// fuck using external libraries. we roll our own (bad) http implementation here

fn main() -> Result<()> {
    let mut socket = TcpStream::connect(HOST)?;
    socket.write_all(REQUEST)?;
    socket.flush()?;

    read_headers(&mut socket, |_, _| {})?; // headers
    let mut chunk = ChunkReader::new(socket)?;

    let mut length = 0;
    read_headers(&mut chunk, |name, value| {
        dbg!((name, value));
        if name == "Content-Length" {
            length = value.parse::<usize>().unwrap();
        }
    })?;

    let mut file = vec![0; length];
    chunk.read_exact(&mut file)?;

    fs::write("out.png", file)?;
    Ok(())
}

fn read_headers(reader: &mut impl Read, mut callback: impl FnMut(&str, &str)) -> Result<()> {
    let mut buf = Vec::new();
    loop {
        read_until(reader, b'\n', &mut buf)?;
        let line = String::from_utf8_lossy(&buf);
        let line = line.trim();

        if line == "" {
            break Ok(());
        } else if let Some((name, value)) = line.split_once(": ") {
            callback(name, value);
        }

        buf.clear();
    }
}

fn read_chunk_len(reader: &mut impl Read) -> Result<usize> {
    let mut buf = Vec::new();
    read_until(reader, b'\n', &mut buf)?;
    let line = String::from_utf8_lossy(&buf);
    Ok(usize::from_str_radix(dbg!(line.trim()), 16)?)
}

fn read_until(reader: &mut impl Read, until: u8, buf: &mut Vec<u8>) -> Result<()> {
    // todo: this is bad
    loop {
        let mut next = [0];
        reader.read_exact(&mut next)?;
        if next == [until] {
            return Ok(());
        }

        buf.push(next[0]);
    }
}

struct ChunkReader<T: Read> {
    inner: T,
    chunk: usize,
    idx: usize,
}

impl<T: Read> ChunkReader<T> {
    fn new(mut inner: T) -> Result<Self> {
        let chunk = read_chunk_len(&mut inner)?;
        dbg!(chunk);
        Ok(Self {
            inner,
            chunk,
            idx: 0,
        })
    }

    fn chunk_end(&mut self) -> Result<()> {
        let mut buf = [0; 2];
        self.inner.read_exact(&mut buf)?; // should be \r\n
        self.chunk = read_chunk_len(&mut self.inner)?;
        self.idx = 0;
        Ok(())
    }
}

impl<T: Read> Read for ChunkReader<T> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.idx == self.chunk {
            self.chunk_end().unwrap();
        }

        let len = buf.len().min(self.chunk - self.idx);
        let read = self.inner.read(&mut buf[..len])?;
        self.idx += read;

        Ok(read)
    }
}
