use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
fn main() -> std::io::Result<()> {
    let mut s = UnixStream::connect("/tmp/pdf.sock")?;
    s.write_all(b"HEAD /invoice.pdf HTTP/1.1\r\nHost: localhost\r\n\r\n")?;
    for line in BufReader::new(s).lines().map_while(Result::ok) {
        if let Some((k, v)) = line.split_once(':') {
            println!("{{\"header\":\"{}\",\"value\":\"{}\"}}", k.trim(), v.trim());
        }
    }
    Ok(())
}
#[allow(dead_code)]
fn trim_newlines(s: &str) -> &str { s.trim_end_matches(['\r', '\n']) }
