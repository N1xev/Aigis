use std::net::TcpStream;
use std::time::Duration;

/// Check if an HTTP endpoint returns the expected status code.
pub fn check_http(url: &str, expected: u16) -> bool {
    let url = url
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .trim_start_matches("HTTP://")
        .trim_start_matches("HTTPS://");
    let (host, port) = if let Some((h, p)) = url.split_once(':') {
        let port: u16 = p
            .split('/')
            .next()
            .and_then(|s| s.parse().ok())
            .unwrap_or(80);
        (h, port)
    } else {
        (url, 80)
    };

    let addr = format!("{}:{}", host, port);
    let Ok(addr) = addr.parse() else {
        return false;
    };

    if let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_secs(2)) {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
        use std::io::{Read, Write};
        let request = format!("GET / HTTP/1.0\r\nHost: {}\r\nConnection: close\r\n\r\n", host);
        let _ = stream.write_all(request.as_bytes());

        let mut response = String::new();
        if stream.read_to_string(&mut response).is_ok()
            && let Some(status_line) = response.lines().next()
            && let Some(code_str) = status_line.split(' ').nth(1)
            && let Ok(code) = code_str.parse::<u16>()
        {
            return code == expected;
        }
    }
    false
}

/// Check if a TCP port is open on localhost.
pub fn check_port(port: u16) -> bool {
    let addr = format!("127.0.0.1:{}", port);
    let Ok(addr) = addr.parse() else {
        return false;
    };
    TcpStream::connect_timeout(&addr, Duration::from_secs(1)).is_ok()
}

/// Check if a process with the given name is running (via pgrep).
pub fn check_process(name: &str) -> bool {
    std::process::Command::new("pgrep")
        .arg("-x")
        .arg(name)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}
