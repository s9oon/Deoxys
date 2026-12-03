use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

use oauth2::CsrfToken;
use oauth2::url::Url;

/// Blocks until the browser hits the redirect URI, then returns Google's `code`.
pub fn wait_for_redirect(listener: TcpListener, csrf_token: &CsrfToken) -> Result<String, String> {
    for stream in listener.incoming() {
        let mut stream = stream.map_err(|e| e.to_string())?;

        // Request line looks like: GET /?state=...&code=...&scope=... HTTP/1.1
        let mut request_line = String::new();
        BufReader::new(&stream)
            .read_line(&mut request_line)
            .map_err(|e| e.to_string())?;

        let Some(path) = request_line.split_whitespace().nth(1) else {
            continue;
        };
        // query_pairs() also percent-decodes (Google's codes contain '/')
        let url = Url::parse(&format!("http://127.0.0.1{path}")).map_err(|e| e.to_string())?;

        let mut code = None;
        let mut state = None;
        let mut error = None;
        for (key, value) in url.query_pairs() {
            match key.as_ref() {
                "code" => code = Some(value.into_owned()),
                "state" => state = Some(value.into_owned()),
                "error" => error = Some(value.into_owned()),
                _ => {}
            }
        }

        // e.g. the browser asking for /favicon.ico
        if code.is_none() && error.is_none() {
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
            continue;
        }

        let body = "You can close this tab and go back to Deoxys.";
        let _ = write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );

        if let Some(error) = error {
            return Err(format!("Google returned an error: {error}"));
        }
        if state.as_deref() != Some(csrf_token.secret().as_str()) {
            return Err("state does not match CSRF token".to_string());
        }
        return code.ok_or_else(|| "no code in redirect".to_string());
    }

    Err("redirect listener closed".to_string())
}
