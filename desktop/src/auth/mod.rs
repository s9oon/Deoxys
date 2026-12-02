//! Google sign-in. The only place that knows the order of steps:
//! PKCE + port + URL (start) -> browser -> redirect -> backend exchange (finish).

mod google;
mod pkce;
mod redirect;

use std::net::TcpListener;

use crate::api::{self, GoogleLogin, LoginResponse};

/// Any login failure, as a message the UI can show. Send + Sync so it can cross threads.
pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// Everything `finish` needs, made on the UI thread by `start`
pub struct PendingLogin {
    /// Google's sign-in page; open this in the browser
    pub url: String,
    listener: TcpListener,
    verifier: String,
    state: String,
    redirect_uri: String,
}

/// UI thread: makes the PKCE values, binds the port, returns the URL to open
pub fn start() -> Result<PendingLogin, Error> {
    let verifier = pkce::random_string();
    let state = pkce::random_string();

    // Port 0 = the OS picks a free one
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let redirect_uri = format!("http://127.0.0.1:{}", listener.local_addr()?.port());

    let url = google::sign_in_url(&redirect_uri, &pkce::challenge(&verifier), &state);

    Ok(PendingLogin {
        url: url.into(),
        listener,
        verifier,
        state,
        redirect_uri,
    })
}

/// Background: waits for Google's redirect, then trades the code with the backend.
/// Blocking; run it in `background_spawn`.
pub fn finish(pending: PendingLogin) -> Result<LoginResponse, Error> {
    let code = redirect::wait_for_code(&pending.listener, &pending.state)?;

    let session = api::google_login(&GoogleLogin {
        code,
        code_verifier: pending.verifier,
        redirect_uri: pending.redirect_uri,
    })?;

    Ok(session)
}
