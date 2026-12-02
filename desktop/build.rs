// Bakes selected values from the root .env into the binary (read with env!).
// Only the keys listed here are forwarded, so secrets in .env never reach desktop.
const KEYS: [&str; 2] = ["GOOGLE_CLIENT_ID", "BACKEND_URL"];

fn main() {
    println!("cargo:rerun-if-changed=../.env");
    for key in KEYS {
        println!("cargo:rerun-if-env-changed={key}");
    }

    // Missing .env is fine (CI): real environment variables are used instead
    let _ = dotenvy::from_path("../.env");

    for key in KEYS {
        if let Ok(value) = std::env::var(key) {
            println!("cargo:rustc-env={key}={value}");
        }
    }
}
