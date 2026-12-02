//! Catches Google's redirect on a local port and pulls the login code out of it.

use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    thread,
    time::{Duration, Instant},
};

use url::Url;

use super::Error;

/// How long to wait for the user to finish signing in before giving up
const LOGIN_TIMEOUT: Duration = Duration::from_secs(5 * 60);

/// Waits for the browser to land on our port with `?code=...&state=...`.
/// Ignores unrelated connections (favicon requests, browser pre-connects).
pub fn wait_for_code(listener: &TcpListener, expected_state: &str) -> Result<String, Error> {
    // Non-blocking accept so we can stop at the deadline instead of waiting forever
    listener.set_nonblocking(true)?;
    let deadline = Instant::now() + LOGIN_TIMEOUT;

    while Instant::now() < deadline {
        match listener.accept() {
            Ok((stream, _)) => {
                if let Some(result) = handle(stream, expected_state)? {
                    return result;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(100));
            }
            Err(e) => return Err(e.into()),
        }
    }

    Err("Sign-in timed out".into())
}

/// Reads one request. Returns None if it wasn't Google's redirect, so the loop keeps waiting.
fn handle(mut stream: TcpStream, expected_state: &str) -> Result<Option<Result<String, Error>>, Error> {
    stream.set_nonblocking(false)?;
    // A browser pre-connect sends nothing; don't let it hang us
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;

    // "GET /?code=4%2F0Aea...&state=... HTTP/1.1"
    let mut request_line = String::new();
    if BufReader::new(&stream).read_line(&mut request_line).is_err() {
        return Ok(None);
    }
    let Some(path) = request_line.split_whitespace().nth(1) else {
        return Ok(None);
    };

    // url decodes %2F etc. for us
    let url = Url::parse(&format!("http://localhost{path}"))?;
    let param = |name: &str| {
        url.query_pairs()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
    };

    // Anything without code/error (e.g. /favicon.ico) isn't the redirect
    let (code, error) = (param("code"), param("error"));
    if code.is_none() && error.is_none() {
        respond(&mut stream, "404 Not Found", "");
        return Ok(None);
    }

    let result = if param("state").as_deref() != Some(expected_state) {
        // Someone else started this login; never use its code
        Err("Sign-in state mismatch".into())
    } else if let Some(error) = error {
        // e.g. access_denied when the user clicks Cancel on Google's page
        Err(format!("Google sign-in failed: {error}").into())
    } else {
        Ok(code.expect("checked above"))
    };

    let page = match &result {
        Ok(_) => "Signed in to Deoxys. You can close this tab.",
        Err(_) => "Sign-in failed. You can close this tab and try again in Deoxys.",
    };
    respond(&mut stream, "200 OK", page);

    Ok(Some(result))
}

/// Sends a minimal HTML reply so the browser tab shows something
fn respond(stream: &mut TcpStream, status: &str, body: &str) {
    let html = format!("<!doctype html><meta charset=utf-8><title>Deoxys</title><p>{body}</p>");
    let reply = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}",
        html.len()
    );
    // The browser may already have gone; nothing useful to do on failure
    let _ = stream.write_all(reply.as_bytes());
}
